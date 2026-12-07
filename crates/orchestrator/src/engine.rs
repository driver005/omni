use std::collections::VecDeque;
use std::sync::Arc;

use contracts::{NodeDefinition, NodeKind, StartWorkflow};
use durable::{EventKind, HistoryStore, Replay};
use errors::{AppError, ErrorKind};
use outbox::{OutboxEvent, OutboxStore};
use uuid::Uuid;

use crate::{
    ControlTokenVerifier, DagIndex, ExecutionRecord, ExecutionStatus, JoinVerdict, NewExecution,
    NewTask, TaskOutcome, TaskRecord, TaskStore, WorkflowStore,
};

/// Request tuple used by the spawn worklist: node id, loop iteration, branch index.
type SpawnRequest = (String, u32, Option<u32>);

/// Blind DAG walker.
///
/// The engine sees node kinds, edges, join policies, control tokens and opaque ciphertext
/// strings. It never decrypts, never inspects payload bytes and never logs ciphertext.
pub struct Engine {
    pub(crate) tasks: Arc<dyn TaskStore>,
    pub(crate) workflows: Arc<dyn WorkflowStore>,
    pub(crate) verifier: ControlTokenVerifier,
    pub(crate) outbox: Option<Arc<dyn OutboxStore>>,
    pub(crate) history: Arc<dyn HistoryStore>,
}

impl Engine {
    /// Starts building an engine.
    #[must_use]
    pub fn builder(
        tasks: Arc<dyn TaskStore>,
        workflows: Arc<dyn WorkflowStore>,
        verifier: ControlTokenVerifier,
    ) -> crate::EngineBuilder {
        crate::EngineBuilder::new(tasks, workflows, verifier)
    }

    /// Creates an execution for a definition and spawns its start nodes.
    pub async fn start_workflow(&self, request: &StartWorkflow) -> Result<String, AppError> {
        let definition = self
            .workflows
            .definition(&request.name, request.version)
            .await?
            .ok_or_else(|| {
                AppError::not_found(format!("workflow definition not found: {}", request.name))
            })?;

        let execution = NewExecution::builder()
            .name(&request.name)
            .version(definition.version)
            .input_ciphertext(&request.input_ciphertext)
            .input_key_id(&request.input_key_id)
            .recipient_key_id(&request.recipient_key_id)
            .build()?;
        let execution_id = self.workflows.create_execution(&execution).await?;
        self.append(
            &execution_id,
            EventKind::ExecutionStarted,
            serde_json::json!({ "status": ExecutionStatus::Running.as_str() }),
        )
        .await?;

        let dag = DagIndex::new(definition);
        let starts: Vec<SpawnRequest> = dag
            .start_nodes()
            .into_iter()
            .map(|node| (node.id.clone(), 0, None))
            .collect();

        tracing::info!(
            execution_id = %execution_id,
            workflow = request.name,
            start_nodes = starts.len(),
            "workflow started"
        );
        self.spawn_many(
            &dag,
            &execution_id,
            &request.input_ciphertext,
            &request.input_key_id,
            starts,
        )
        .await?;
        Ok(execution_id)
    }

    /// Applies one worker result and advances the owning execution.
    ///
    /// Returns `false` when the task was already terminal, which makes duplicate webhook
    /// deliveries idempotent.
    pub async fn on_task_terminal(
        &self,
        task_id: &str,
        result: &TaskOutcome,
    ) -> Result<bool, AppError> {
        let task = self
            .tasks
            .get(task_id)
            .await?
            .ok_or_else(|| AppError::not_found(format!("task not found: {task_id}")))?;

        if task.status().is_terminal() {
            tracing::debug!(
                task_id,
                status = task.status().as_str(),
                "duplicate terminal result ignored"
            );
            return Ok(false);
        }

        if let Some(token) = result.control_token() {
            self.verifier.verify(token)?;
        }

        if result.succeeded() {
            self.tasks
                .finish(
                    task_id,
                    true,
                    result.output_ciphertext(),
                    result.output_key_id(),
                    result.control_token(),
                )
                .await?;
            self.append_task_event(&task, EventKind::TaskCompleted, task.attempt())
                .await?;
            tracing::info!(task_id, node_id = task.node_id(), "task completed");
            let was_terminal = self.execution_is_terminal(task.workflow_id()).await?;
            self.advance(&task, result).await?;
            self.append_execution_terminal(task.workflow_id(), was_terminal)
                .await?;
            return Ok(true);
        }

        if task.attempt() + 1 < task.max_attempts() {
            let attempt = task.attempt();
            self.tasks.requeue(task_id).await?;
            self.append_task_event(&task, EventKind::TaskFailed, attempt)
                .await?;
            tracing::info!(
                task_id,
                node_id = task.node_id(),
                next_attempt = task.attempt() + 1,
                "task requeued for retry"
            );
            return Ok(true);
        }

        self.tasks
            .finish(
                task_id,
                false,
                result.output_ciphertext(),
                result.output_key_id(),
                result.control_token(),
            )
            .await?;
        if let Some(code) = result
            .control_token()
            .and_then(|token| token.error_code.as_deref())
        {
            // `finish` clears error_code, so the connector code is stamped afterwards.
            self.tasks.fail(task_id, code).await?;
        }
        self.append_task_event(&task, EventKind::TaskFailed, task.attempt())
            .await?;
        tracing::warn!(
            task_id,
            node_id = task.node_id(),
            attempts = task.max_attempts(),
            "task failed permanently"
        );
        let was_terminal = self.execution_is_terminal(task.workflow_id()).await?;
        self.advance_failure(&task).await?;
        self.append_execution_terminal(task.workflow_id(), was_terminal)
            .await?;
        Ok(true)
    }

    /// Loads one execution.
    pub async fn execution(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, AppError> {
        self.workflows.execution(execution_id).await
    }

    /// Rebuilds execution state by folding its durable history.
    ///
    /// This is the crash-recovery entry point: a restarted engine calls it instead of trusting
    /// in-memory maps. An empty history reports the execution as not found.
    pub async fn resume(&self, execution_id: &str) -> Result<durable::ExecutionState, AppError> {
        let id = Uuid::parse_str(execution_id)
            .map_err(|_| AppError::not_found(format!("execution not found: {execution_id}")))?;
        let events = self.history.read(id).await?;
        if events.is_empty() {
            return Err(AppError::not_found(format!(
                "execution history not found: {execution_id}"
            )));
        }
        Replay::fold(&events)
    }

    /// Appends one event at the next sequence, retrying once on a sequence conflict.
    ///
    /// `latest_sequence` followed by an append is not atomic. A concurrent writer that takes
    /// the same sequence is rejected by the store and the read is retried exactly once.
    async fn append(
        &self,
        execution_id: &str,
        kind: EventKind,
        payload: serde_json::Value,
    ) -> Result<i64, AppError> {
        let id = Uuid::parse_str(execution_id)
            .map_err(|_| AppError::not_found(format!("execution not found: {execution_id}")))?;
        let mut retried = false;
        loop {
            let sequence = self.history.latest_sequence(id).await?.saturating_add(1);
            let event = durable::ExecutionEvent::builder()
                .execution_id(id)
                .sequence(sequence)
                .kind(kind)
                .payload(payload.clone())
                .build()?;
            match self.history.append(&event).await {
                Ok(()) => return Ok(sequence),
                Err(error) if !retried && error.kind() == ErrorKind::Conflict => retried = true,
                Err(error) => return Err(error),
            }
        }
    }

    /// Records a task lifecycle transition. Payloads stay identifier-only.
    async fn append_task_event(
        &self,
        task: &TaskRecord,
        kind: EventKind,
        attempt: u32,
    ) -> Result<(), AppError> {
        self.append(
            task.workflow_id(),
            kind,
            serde_json::json!({
                "node_id": task.node_id(),
                "task_id": task.id(),
                "attempt": attempt,
            }),
        )
        .await?;
        Ok(())
    }

    /// Records the execution's terminal event when this call is the one that reached it.
    ///
    /// The guard is the execution status read before the advancing step, so a duplicate webhook
    /// or a concurrent finisher cannot append a second terminal event through this path.
    async fn append_execution_terminal(
        &self,
        execution_id: &str,
        was_terminal: bool,
    ) -> Result<(), AppError> {
        if was_terminal {
            return Ok(());
        }
        let Some(execution) = self.workflows.execution(execution_id).await? else {
            return Ok(());
        };
        let kind = match execution.status() {
            ExecutionStatus::Completed => EventKind::ExecutionCompleted,
            ExecutionStatus::Failed | ExecutionStatus::Cancelled => EventKind::ExecutionFailed,
            ExecutionStatus::Pending | ExecutionStatus::Running | ExecutionStatus::Paused => {
                return Ok(());
            }
        };
        self.append(
            execution_id,
            kind,
            serde_json::json!({ "status": execution.status().as_str() }),
        )
        .await?;
        Ok(())
    }

    /// Reports whether the execution is already terminal before a transition is attempted.
    async fn execution_is_terminal(&self, execution_id: &str) -> Result<bool, AppError> {
        let execution = self.workflows.execution(execution_id).await?;
        Ok(execution.is_some_and(|record| record.status().is_terminal()))
    }

    /// Drains the spawn worklist, creating tasks and walking structural nodes.
    async fn spawn_many(
        &self,
        dag: &DagIndex,
        execution_id: &str,
        input_ciphertext: &str,
        input_key_id: &str,
        initial: Vec<SpawnRequest>,
    ) -> Result<(), AppError> {
        let mut queue: VecDeque<SpawnRequest> = initial.into();

        while let Some((node_id, iteration, branch_index)) = queue.pop_front() {
            let Some(node) = dag.node(&node_id).cloned() else {
                return Err(AppError::internal(format!(
                    "workflow references unknown node: {node_id}"
                )));
            };

            match node.kind {
                NodeKind::Task | NodeKind::Switch | NodeKind::DoWhile | NodeKind::DynamicFork => {
                    let task = self
                        .create_task(
                            execution_id,
                            &node,
                            input_ciphertext,
                            input_key_id,
                            iteration,
                            branch_index,
                            dag.first_join_ahead(&node.id),
                        )
                        .await?;
                    self.append_task_event(&task, EventKind::TaskScheduled, task.attempt())
                        .await?;
                }
                NodeKind::Fork => {
                    for (index, edge) in dag.successors(&node.id, None).into_iter().enumerate() {
                        let branch = edge
                            .branch_index
                            .unwrap_or(u32::try_from(index).unwrap_or(0));
                        queue.push_back((edge.to.clone(), iteration, Some(branch)));
                    }
                }
                NodeKind::Join => match self.evaluate_join(dag, execution_id, &node).await? {
                    JoinVerdict::Wait => {}
                    JoinVerdict::Advance(requests) => queue.extend(requests),
                    JoinVerdict::Fail => {
                        self.workflows
                            .set_execution_status(execution_id, ExecutionStatus::Failed)
                            .await?;
                        return Ok(());
                    }
                },
                NodeKind::Event => {
                    self.emit_event(execution_id, &node, input_ciphertext)
                        .await?;
                    queue.extend(
                        dag.successors(&node.id, None)
                            .into_iter()
                            .map(|edge| (edge.to.clone(), iteration, None)),
                    );
                }
                NodeKind::SubWorkflow => {
                    self.start_child(execution_id, &node, input_ciphertext, input_key_id)
                        .await?;
                }
                NodeKind::Terminate => {
                    self.workflows
                        .set_execution_status(execution_id, ExecutionStatus::Completed)
                        .await?;
                    tracing::info!(execution_id, node_id = node.id, "workflow completed");
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn create_task(
        &self,
        execution_id: &str,
        node: &NodeDefinition,
        input_ciphertext: &str,
        input_key_id: &str,
        iteration: u32,
        branch_index: Option<u32>,
        join_node_id: Option<String>,
    ) -> Result<TaskRecord, AppError> {
        let task_type = if node.task_type.is_empty() {
            node.id.clone()
        } else {
            node.task_type.clone()
        };
        let mut builder = NewTask::builder()
            .workflow_id(execution_id)
            .node_id(&node.id)
            .task_type(task_type)
            .input_ciphertext(input_ciphertext)
            .input_key_id(input_key_id)
            .result_key_id(&node.result_key_id)
            .attempt(0)
            .iteration(iteration)
            .max_attempts(node.max_attempts)
            .timeout_ms(node.timeout_ms);
        if let Some(branch) = branch_index {
            builder = builder.branch_index(branch);
        }
        if let Some(join) = join_node_id {
            builder = builder.join_node_id(join);
        }

        let task = self.tasks.create_task(&builder.build()?).await?;
        tracing::debug!(
            task_id = task.id(),
            node_id = task.node_id(),
            attempt = task.attempt(),
            "task created"
        );
        Ok(task)
    }

    async fn evaluate_join(
        &self,
        dag: &DagIndex,
        execution_id: &str,
        node: &NodeDefinition,
    ) -> Result<JoinVerdict, AppError> {
        let counts = self.tasks.count_children(execution_id, &node.id).await?;
        if counts.is_empty() {
            return Ok(JoinVerdict::Wait);
        }

        let policy = node.join_policy;
        let satisfied = policy.is_satisfied(counts.succeeded(), counts.finished(), counts.total());
        let exhausted = counts.finished() == counts.total();
        let failed =
            policy.is_failed(counts.finished(), counts.total()) || (exhausted && !satisfied);

        tracing::debug!(
            join = node.id,
            total = counts.total(),
            succeeded = counts.succeeded(),
            finished = counts.finished(),
            "join evaluated"
        );

        if satisfied {
            if self
                .join_already_spawned(dag, execution_id, &node.id)
                .await?
            {
                return Ok(JoinVerdict::Wait);
            }
            let requests = dag
                .successors(&node.id, None)
                .into_iter()
                .map(|edge| (edge.to.clone(), 0, None))
                .collect();
            Ok(JoinVerdict::Advance(requests))
        } else if failed {
            Ok(JoinVerdict::Fail)
        } else {
            Ok(JoinVerdict::Wait)
        }
    }

    async fn join_already_spawned(
        &self,
        dag: &DagIndex,
        execution_id: &str,
        join_node_id: &str,
    ) -> Result<bool, AppError> {
        let targets: Vec<&str> = dag
            .successors(join_node_id, None)
            .into_iter()
            .map(|edge| edge.to.as_str())
            .collect();
        if targets.is_empty() {
            return Ok(false);
        }
        let tasks = self.tasks.list_by_workflow(execution_id).await?;
        Ok(tasks
            .iter()
            .any(|task| targets.iter().any(|target| *target == task.node_id())))
    }

    async fn emit_event(
        &self,
        execution_id: &str,
        node: &NodeDefinition,
        input_ciphertext: &str,
    ) -> Result<(), AppError> {
        let Some(outbox) = self.outbox.as_ref() else {
            tracing::debug!(node_id = node.id, "no outbox wired, event skipped");
            return Ok(());
        };
        let event_type = if node.task_type.is_empty() {
            "workflow.event"
        } else {
            &node.task_type
        };
        let event = OutboxEvent::builder()
            .event_type(event_type)
            .payload(input_ciphertext)
            .aggregate_id(execution_id)
            .build()?;
        outbox.append(&event).await?;
        tracing::info!(
            execution_id,
            node_id = node.id,
            event_type,
            "workflow event emitted"
        );
        Ok(())
    }

    async fn start_child(
        &self,
        execution_id: &str,
        node: &NodeDefinition,
        input_ciphertext: &str,
        input_key_id: &str,
    ) -> Result<(), AppError> {
        let name = if node.task_type.is_empty() {
            node.id.clone()
        } else {
            node.task_type.clone()
        };
        let Some(definition) = self.workflows.definition(&name, 0).await? else {
            return Err(AppError::not_found(format!(
                "child workflow definition not found: {name}"
            )));
        };
        let child = NewExecution::builder()
            .name(&name)
            .version(definition.version)
            .input_ciphertext(input_ciphertext)
            .input_key_id(input_key_id)
            .recipient_key_id(&node.recipient_key_id)
            .build()?;
        let child_id = self.workflows.create_execution(&child).await?;
        self.append(
            &child_id,
            EventKind::ExecutionStarted,
            serde_json::json!({ "status": ExecutionStatus::Running.as_str() }),
        )
        .await?;
        self.workflows
            .set_child_execution(execution_id, &child_id)
            .await?;
        tracing::info!(
            execution_id,
            child_execution_id = child_id,
            node_id = node.id,
            "child workflow started"
        );

        let child_dag = DagIndex::new(definition);
        let starts: Vec<SpawnRequest> = child_dag
            .start_nodes()
            .into_iter()
            .map(|start| (start.id.clone(), 0, None))
            .collect();
        Box::pin(self.spawn_many(
            &child_dag,
            &child_id,
            input_ciphertext,
            input_key_id,
            starts,
        ))
        .await
    }

    async fn advance(&self, task: &TaskRecord, outcome: &TaskOutcome) -> Result<(), AppError> {
        let Some(execution) = self.workflows.execution(task.workflow_id()).await? else {
            return Err(AppError::not_found(format!(
                "execution not found: {}",
                task.workflow_id()
            )));
        };
        if execution.status().is_terminal() {
            tracing::debug!(
                execution_id = task.workflow_id(),
                status = execution.status().as_str(),
                "execution already terminal, advance skipped"
            );
            return Ok(());
        }

        let Some(definition) = self
            .workflows
            .definition(execution.name(), execution.version())
            .await?
        else {
            return Err(AppError::not_found(format!(
                "workflow definition not found: {}",
                execution.name()
            )));
        };
        let dag = DagIndex::new(definition);
        let Some(node) = dag.node(task.node_id()).cloned() else {
            return Err(AppError::not_found(format!(
                "node not found: {}",
                task.node_id()
            )));
        };

        let requests = self.next_requests(&dag, task, &node, outcome)?;
        if requests.is_empty() {
            return Ok(());
        }
        self.spawn_many(
            &dag,
            task.workflow_id(),
            task.input_ciphertext(),
            task.input_key_id(),
            requests,
        )
        .await
    }

    fn next_requests(
        &self,
        dag: &DagIndex,
        task: &TaskRecord,
        node: &NodeDefinition,
        outcome: &TaskOutcome,
    ) -> Result<Vec<SpawnRequest>, AppError> {
        let iteration = task.iteration();
        match node.kind {
            NodeKind::Task => Ok(dag
                .successors(&node.id, None)
                .into_iter()
                .map(|edge| (edge.to.clone(), iteration, None))
                .collect()),
            NodeKind::Switch => {
                let token = outcome.control_token().ok_or_else(|| {
                    AppError::bad_request("switch result is missing its control token")
                })?;
                let branch = token.branch_id.ok_or_else(|| {
                    AppError::bad_request("switch control token is missing branch_id")
                })?;
                let successors = dag.successors(&node.id, Some(branch));
                if successors.is_empty() {
                    return Err(AppError::bad_request(format!(
                        "switch node {} has no branch {branch}",
                        node.id
                    )));
                }
                Ok(successors
                    .into_iter()
                    .map(|edge| (edge.to.clone(), iteration, Some(branch)))
                    .collect())
            }
            NodeKind::DoWhile => {
                let token = outcome.control_token();
                let keep_looping = token.and_then(|token| token.continue_loop).unwrap_or(false);
                if keep_looping {
                    let next = iteration.saturating_add(1);
                    if next < node.max_iterations.max(1) {
                        return Ok(vec![(node.id.clone(), next, None)]);
                    }
                    tracing::warn!(
                        node_id = node.id,
                        max_iterations = node.max_iterations,
                        "do-while iteration cap reached, exiting loop"
                    );
                }
                Ok(dag
                    .successors(&node.id, None)
                    .into_iter()
                    .filter(|edge| edge.to != node.id)
                    .map(|edge| (edge.to.clone(), iteration, None))
                    .collect())
            }
            NodeKind::DynamicFork => {
                let tokens = outcome.control_token();
                let requested = tokens.and_then(|token| token.branch_count).unwrap_or(1);
                let count = requested.clamp(1, MAX_DYNAMIC_BRANCHES);
                let Some(edge) = dag.successors(&node.id, None).into_iter().next() else {
                    return Ok(Vec::new());
                };
                Ok((0..count)
                    .map(|index| (edge.to.clone(), iteration, Some(index)))
                    .collect())
            }
            NodeKind::SubWorkflow => Ok(Vec::new()),
            NodeKind::Event | NodeKind::Terminate | NodeKind::Fork | NodeKind::Join => {
                Ok(Vec::new())
            }
        }
    }

    async fn advance_failure(&self, task: &TaskRecord) -> Result<(), AppError> {
        let Some(join_node_id) = task.join_node_id() else {
            self.workflows
                .set_execution_status(task.workflow_id(), ExecutionStatus::Failed)
                .await?;
            tracing::warn!(
                execution_id = task.workflow_id(),
                node_id = task.node_id(),
                "workflow failed after task failure"
            );
            return Ok(());
        };

        let Some(execution) = self.workflows.execution(task.workflow_id()).await? else {
            return Ok(());
        };
        if execution.status().is_terminal() {
            return Ok(());
        }
        let Some(definition) = self
            .workflows
            .definition(execution.name(), execution.version())
            .await?
        else {
            return Ok(());
        };
        let dag = DagIndex::new(definition);
        let Some(join_node) = dag.node(join_node_id).cloned() else {
            return Ok(());
        };

        match self
            .evaluate_join(&dag, task.workflow_id(), &join_node)
            .await?
        {
            JoinVerdict::Wait => {}
            JoinVerdict::Advance(requests) => {
                self.spawn_many(
                    &dag,
                    task.workflow_id(),
                    task.input_ciphertext(),
                    task.input_key_id(),
                    requests,
                )
                .await?;
            }
            JoinVerdict::Fail => {
                self.workflows
                    .set_execution_status(task.workflow_id(), ExecutionStatus::Failed)
                    .await?;
            }
        }
        Ok(())
    }
}

/// Hard ceiling on DYNAMIC_FORK width, matching the control token shape limit.
const MAX_DYNAMIC_BRANCHES: u32 = 4096;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use contracts::{
        ControlToken, JoinPolicy, NodeDefinition, NodeKind, StartWorkflow, TaskStatus,
        WorkflowDefinition, WorkflowEdge,
    };
    use durable::{
        EventKind, ExecutionStatus as DurableExecutionStatus, HistoryStore, InMemoryHistoryStore,
    };
    use errors::ErrorKind;
    use outbox::{InMemoryOutboxStore, OutboxStore};

    use super::Engine;
    use crate::{
        ControlTokenVerifier, ExecutionStatus, InMemoryTaskStore, InMemoryWorkflowStore,
        TaskOutcome, TaskRecord, TaskStore, WorkflowStore,
    };

    const SECRET: &str = "test-secret-key-0123456789";

    fn node(id: &str, kind: NodeKind) -> NodeDefinition {
        NodeDefinition {
            id: id.to_owned(),
            kind,
            task_type: format!("type-{id}"),
            recipient_key_id: "recipient-key".to_owned(),
            result_key_id: String::new(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 3,
            timeout_ms: 0,
            max_iterations: 1,
        }
    }

    fn join_node(id: &str, policy: JoinPolicy) -> NodeDefinition {
        let mut definition = node(id, NodeKind::Join);
        definition.join_policy = policy;
        definition
    }

    fn edge(from: &str, to: &str, branch: Option<u32>) -> WorkflowEdge {
        WorkflowEdge {
            from: from.to_owned(),
            to: to.to_owned(),
            branch_index: branch,
        }
    }

    struct Harness {
        engine: Engine,
        tasks: Arc<InMemoryTaskStore>,
        workflows: Arc<InMemoryWorkflowStore>,
        outbox: Arc<InMemoryOutboxStore>,
        history: Arc<InMemoryHistoryStore>,
        verifier: ControlTokenVerifier,
    }

    impl Harness {
        fn new(definition: WorkflowDefinition) -> Self {
            let tasks = Arc::new(InMemoryTaskStore::new());
            let workflows = Arc::new(InMemoryWorkflowStore::new());
            workflows.insert_definition(definition);
            let outbox = Arc::new(InMemoryOutboxStore::new());
            let history = Arc::new(InMemoryHistoryStore::new());
            let verifier = ControlTokenVerifier::new(SECRET).expect("verifier");
            let engine = Engine::builder(tasks.clone(), workflows.clone(), verifier.clone())
                .outbox(outbox.clone() as Arc<dyn OutboxStore>)
                .history(history.clone() as Arc<dyn HistoryStore>)
                .build()
                .expect("engine builds");
            Self {
                engine,
                tasks,
                workflows,
                outbox,
                history,
                verifier,
            }
        }

        async fn start(&self, name: &str) -> String {
            let request = StartWorkflow {
                name: name.to_owned(),
                version: 0,
                input_ciphertext: "seed-cipher".to_owned(),
                input_key_id: "seed-key".to_owned(),
                recipient_key_id: "recipient-key".to_owned(),
            };
            self.engine.start_workflow(&request).await.expect("start")
        }

        async fn tasks_of(&self, execution_id: &str) -> Vec<TaskRecord> {
            self.tasks
                .list_by_workflow(execution_id)
                .await
                .expect("list")
        }

        async fn events(&self, execution_id: &str) -> Vec<durable::ExecutionEvent> {
            let id = uuid::Uuid::parse_str(execution_id).expect("execution id is a UUID");
            self.history.read(id).await.expect("history")
        }

        async fn one_task(&self, execution_id: &str, node_id: &str) -> TaskRecord {
            self.tasks_of(execution_id)
                .await
                .into_iter()
                .find(|task| task.node_id() == node_id)
                .unwrap_or_else(|| panic!("missing task for node {node_id}"))
        }

        async fn complete(&self, task: &TaskRecord) -> bool {
            self.engine
                .on_task_terminal(task.id(), &TaskOutcome::success("out", "out-key"))
                .await
                .expect("complete")
        }

        async fn complete_with(&self, task: &TaskRecord, outcome: &TaskOutcome) -> bool {
            self.engine
                .on_task_terminal(task.id(), outcome)
                .await
                .expect("complete")
        }

        async fn fail(&self, task: &TaskRecord) -> bool {
            self.engine
                .on_task_terminal(task.id(), &TaskOutcome::failure())
                .await
                .expect("fail")
        }

        async fn fail_with_code(&self, task: &TaskRecord, code: &str) -> bool {
            let token = ControlToken {
                error_code: Some(code.to_owned()),
                ..ControlToken::default()
            };
            let token = ControlTokenVerifier::new(SECRET)
                .expect("verifier")
                .signed(&token)
                .expect("sign");
            self.engine
                .on_task_terminal(task.id(), &TaskOutcome::failure().with_control_token(token))
                .await
                .expect("fail")
        }

        async fn status(&self, execution_id: &str) -> ExecutionStatus {
            self.workflows
                .execution(execution_id)
                .await
                .expect("execution")
                .expect("execution exists")
                .status()
        }

        fn signed_token(&self, token: ControlToken) -> ControlToken {
            self.verifier.signed(&token).expect("sign token")
        }
    }

    fn linear_definition() -> WorkflowDefinition {
        WorkflowDefinition {
            name: "linear".to_owned(),
            version: 1,
            nodes: vec![
                node("a", NodeKind::Task),
                node("b", NodeKind::Task),
                node("done", NodeKind::Terminate),
            ],
            edges: vec![edge("a", "b", None), edge("b", "done", None)],
        }
    }

    #[tokio::test]
    async fn linear_workflow_walks_to_completion() {
        let harness = Harness::new(linear_definition());
        let execution = harness.start("linear").await;

        let tasks = harness.tasks_of(&execution).await;
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].node_id(), "a");
        assert_eq!(tasks[0].input_ciphertext(), "seed-cipher");

        harness.complete(&tasks[0]).await;
        let b = harness.one_task(&execution, "b").await;
        assert_eq!(b.input_ciphertext(), "seed-cipher");

        harness.complete(&b).await;
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Completed);
    }

    fn fork_join_definition() -> WorkflowDefinition {
        WorkflowDefinition {
            name: "fork-join".to_owned(),
            version: 1,
            nodes: vec![
                node("fork", NodeKind::Fork),
                node("b0", NodeKind::Task),
                node("b1", NodeKind::Task),
                node("b2", NodeKind::Task),
                join_node("join", JoinPolicy::Quorum(2)),
                node("after", NodeKind::Task),
                node("done", NodeKind::Terminate),
            ],
            edges: vec![
                edge("fork", "b0", Some(0)),
                edge("fork", "b1", Some(1)),
                edge("fork", "b2", Some(2)),
                edge("b0", "join", None),
                edge("b1", "join", None),
                edge("b2", "join", None),
                edge("join", "after", None),
                edge("after", "done", None),
            ],
        }
    }

    #[tokio::test]
    async fn three_way_fork_satisfies_quorum_join_once() {
        let harness = Harness::new(fork_join_definition());
        let execution = harness.start("fork-join").await;

        let branches = harness.tasks_of(&execution).await;
        assert_eq!(branches.len(), 3);
        let mut indexes: Vec<u32> = branches
            .iter()
            .filter_map(TaskRecord::branch_index)
            .collect();
        indexes.sort_unstable();
        assert_eq!(indexes, vec![0, 1, 2]);
        for branch in &branches {
            assert_eq!(branch.input_ciphertext(), "seed-cipher");
            assert_eq!(branch.join_node_id(), Some("join"));
        }

        harness.complete(&branches[0]).await;
        assert!(
            harness
                .tasks_of(&execution)
                .await
                .iter()
                .all(|task| task.node_id() != "after")
        );

        harness.complete(&branches[1]).await;
        let after = harness.one_task(&execution, "after").await;
        assert_eq!(after.input_ciphertext(), "seed-cipher");

        harness.complete(&branches[2]).await;
        let afters = harness
            .tasks_of(&execution)
            .await
            .into_iter()
            .filter(|task| task.node_id() == "after")
            .count();
        assert_eq!(afters, 1, "join must not spawn its successor twice");

        harness.complete(&after).await;
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Completed);
    }

    fn switch_definition() -> WorkflowDefinition {
        let mut switcher = node("route", NodeKind::Switch);
        switcher.task_type = "router".to_owned();
        WorkflowDefinition {
            name: "switch".to_owned(),
            version: 1,
            nodes: vec![
                switcher,
                node("left", NodeKind::Task),
                node("right", NodeKind::Task),
                node("done", NodeKind::Terminate),
            ],
            edges: vec![
                edge("route", "left", Some(0)),
                edge("route", "right", Some(1)),
                edge("left", "done", None),
                edge("right", "done", None),
            ],
        }
    }

    #[tokio::test]
    async fn switch_activates_only_the_reported_branch() {
        let harness = Harness::new(switch_definition());
        let execution = harness.start("switch").await;
        let route = harness.one_task(&execution, "route").await;

        let token = harness.signed_token(ControlToken {
            branch_id: Some(1),
            ..ControlToken::default()
        });
        harness
            .complete_with(
                &route,
                &TaskOutcome::success("out", "out-key").with_control_token(token),
            )
            .await;

        let tasks = harness.tasks_of(&execution).await;
        assert!(tasks.iter().any(|task| task.node_id() == "right"));
        assert!(!tasks.iter().any(|task| task.node_id() == "left"));
    }

    #[tokio::test]
    async fn switch_rejects_unsigned_control_token() {
        let harness = Harness::new(switch_definition());
        let execution = harness.start("switch").await;
        let route = harness.one_task(&execution, "route").await;

        let token = ControlToken {
            branch_id: Some(0),
            mac: "00".repeat(32),
            ..ControlToken::default()
        };
        let error = harness
            .engine
            .on_task_terminal(
                route.id(),
                &TaskOutcome::success("out", "out-key").with_control_token(token),
            )
            .await
            .expect_err("unsigned token must be rejected");

        assert!(error.to_string().contains("control token"));
    }

    fn loop_definition() -> WorkflowDefinition {
        let mut body = node("loop", NodeKind::DoWhile);
        body.max_iterations = 2;
        WorkflowDefinition {
            name: "loop".to_owned(),
            version: 1,
            nodes: vec![
                body,
                node("after", NodeKind::Task),
                node("done", NodeKind::Terminate),
            ],
            edges: vec![edge("loop", "after", None), edge("after", "done", None)],
        }
    }

    #[tokio::test]
    async fn do_while_stops_at_iteration_cap() {
        let harness = Harness::new(loop_definition());
        let execution = harness.start("loop").await;

        let first = harness.one_task(&execution, "loop").await;
        let keep_going = harness.signed_token(ControlToken {
            continue_loop: Some(true),
            ..ControlToken::default()
        });
        harness
            .complete_with(
                &first,
                &TaskOutcome::success("out", "out-key").with_control_token(keep_going),
            )
            .await;

        let second = harness
            .tasks_of(&execution)
            .await
            .into_iter()
            .filter(|task| task.node_id() == "loop")
            .max_by_key(TaskRecord::iteration)
            .expect("second loop iteration");
        assert_eq!(second.iteration(), 1);

        let keep_going_again = harness.signed_token(ControlToken {
            continue_loop: Some(true),
            ..ControlToken::default()
        });
        harness
            .complete_with(
                &second,
                &TaskOutcome::success("out", "out-key").with_control_token(keep_going_again),
            )
            .await;

        let loops = harness
            .tasks_of(&execution)
            .await
            .into_iter()
            .filter(|task| task.node_id() == "loop")
            .count();
        assert_eq!(loops, 2, "iteration cap must stop the loop");
        assert!(
            harness
                .tasks_of(&execution)
                .await
                .iter()
                .any(|task| task.node_id() == "after")
        );
    }

    #[tokio::test]
    async fn duplicate_result_advances_once() {
        let harness = Harness::new(linear_definition());
        let execution = harness.start("linear").await;
        let a = harness.one_task(&execution, "a").await;

        assert!(harness.complete(&a).await);
        assert!(!harness.complete(&a).await);

        let bs = harness
            .tasks_of(&execution)
            .await
            .into_iter()
            .filter(|task| task.node_id() == "b")
            .count();
        assert_eq!(bs, 1);
    }

    fn retry_definition() -> WorkflowDefinition {
        let mut flaky = node("flaky", NodeKind::Task);
        flaky.max_attempts = 2;
        WorkflowDefinition {
            name: "retry".to_owned(),
            version: 1,
            nodes: vec![flaky, node("done", NodeKind::Terminate)],
            edges: vec![edge("flaky", "done", None)],
        }
    }

    #[tokio::test]
    async fn retry_exhaustion_fails_workflow() {
        let harness = Harness::new(retry_definition());
        let execution = harness.start("retry").await;

        let first = harness.one_task(&execution, "flaky").await;
        assert_eq!(first.attempt(), 0);
        assert!(harness.fail(&first).await);

        let requeued = harness.one_task(&execution, "flaky").await;
        assert_eq!(requeued.attempt(), 1);
        assert_eq!(requeued.status(), TaskStatus::Queued);
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Running);

        assert!(harness.fail(&requeued).await);
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Failed);
        assert_eq!(
            harness.one_task(&execution, "flaky").await.status(),
            TaskStatus::Failed
        );
    }

    #[tokio::test]
    async fn connector_failure_records_its_code() {
        let mut connector = node("connector", NodeKind::Task);
        connector.max_attempts = 1;
        let definition = WorkflowDefinition {
            name: "connector-failure".to_owned(),
            version: 1,
            nodes: vec![connector, node("done", NodeKind::Terminate)],
            edges: vec![edge("connector", "done", None)],
        };
        let harness = Harness::new(definition);
        let execution = harness.start("connector-failure").await;
        let task = harness.one_task(&execution, "connector").await;

        assert!(harness.fail_with_code(&task, "CONNECTOR_ERROR").await);
        let stored = harness.one_task(&execution, "connector").await;
        assert_eq!(stored.status(), TaskStatus::Failed);
        assert_eq!(stored.error_code(), Some("CONNECTOR_ERROR"));
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Failed);
    }

    #[tokio::test]
    async fn quorum_advances_without_all_branches() {
        let harness = Harness::new(fork_join_definition());
        let execution = harness.start("fork-join").await;

        let b0 = harness.one_task(&execution, "b0").await;
        let b1 = harness.one_task(&execution, "b1").await;

        harness.complete(&b0).await;
        harness.fail(&b1).await;
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Running);

        let b2 = harness.one_task(&execution, "b2").await;
        harness.complete(&b2).await;
        assert!(
            harness
                .tasks_of(&execution)
                .await
                .iter()
                .any(|task| task.node_id() == "after")
        );
        assert_eq!(harness.status(&execution).await, ExecutionStatus::Running);
    }

    #[tokio::test]
    async fn event_node_emits_outbox_event() {
        let mut emitter = node("notify", NodeKind::Event);
        emitter.task_type = "workflow.notify".to_owned();
        let definition = WorkflowDefinition {
            name: "events".to_owned(),
            version: 1,
            nodes: vec![emitter, node("done", NodeKind::Terminate)],
            edges: vec![edge("notify", "done", None)],
        };
        let harness = Harness::new(definition);
        let execution = harness.start("events").await;

        let pending = harness.outbox.pending(10).await.expect("pending");
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].event_type(), "workflow.notify");
        assert_eq!(pending[0].aggregate_id(), execution.as_str());

        let task_list = harness.tasks_of(&execution).await;
        assert!(task_list.is_empty(), "event node must not create a task");
    }

    fn single_task_definition() -> WorkflowDefinition {
        WorkflowDefinition {
            name: "single".to_owned(),
            version: 1,
            nodes: vec![
                node("only", NodeKind::Task),
                node("done", NodeKind::Terminate),
            ],
            edges: vec![edge("only", "done", None)],
        }
    }

    #[tokio::test]
    async fn start_records_started_then_one_scheduled_per_task() {
        let harness = Harness::new(fork_join_definition());
        let execution = harness.start("fork-join").await;

        let events = harness.events(&execution).await;
        let kinds: Vec<EventKind> = events.iter().map(durable::ExecutionEvent::kind).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::ExecutionStarted,
                EventKind::TaskScheduled,
                EventKind::TaskScheduled,
                EventKind::TaskScheduled,
            ]
        );
        assert_eq!(events[0].sequence(), 1);
        for event in &events[1..] {
            assert!(event.payload().get("node_id").is_some());
            assert!(event.payload().get("task_id").is_some());
        }
    }

    #[tokio::test]
    async fn completing_only_task_records_completion_and_resume_rebuilds() {
        let harness = Harness::new(single_task_definition());
        let execution = harness.start("single").await;
        let task = harness.one_task(&execution, "only").await;

        assert!(harness.complete(&task).await);

        let events = harness.events(&execution).await;
        let kinds: Vec<EventKind> = events.iter().map(durable::ExecutionEvent::kind).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::ExecutionStarted,
                EventKind::TaskScheduled,
                EventKind::TaskCompleted,
                EventKind::ExecutionCompleted,
            ]
        );

        let state = harness.engine.resume(&execution).await.expect("resume");
        assert_eq!(state.status(), DurableExecutionStatus::Completed);
        let expected = i64::try_from(events.len()).expect("length fits") + 1;
        assert_eq!(state.next_sequence(), expected);
    }

    fn failing_definition() -> WorkflowDefinition {
        let mut only = node("only", NodeKind::Task);
        only.max_attempts = 1;
        WorkflowDefinition {
            name: "always-fails".to_owned(),
            version: 1,
            nodes: vec![only, node("done", NodeKind::Terminate)],
            edges: vec![edge("only", "done", None)],
        }
    }

    #[tokio::test]
    async fn permanently_failed_task_records_failure_and_execution_failed() {
        let harness = Harness::new(failing_definition());
        let execution = harness.start("always-fails").await;
        let task = harness.one_task(&execution, "only").await;

        assert!(harness.fail(&task).await);

        let events = harness.events(&execution).await;
        let kinds: Vec<EventKind> = events.iter().map(durable::ExecutionEvent::kind).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::ExecutionStarted,
                EventKind::TaskScheduled,
                EventKind::TaskFailed,
                EventKind::ExecutionFailed,
            ]
        );
        let failure = &events[2];
        assert_eq!(failure.payload()["node_id"], "only");
        assert_eq!(failure.payload()["task_id"], task.id());
        assert_eq!(failure.payload()["attempt"], 0);

        let state = harness.engine.resume(&execution).await.expect("resume");
        assert_eq!(state.status(), DurableExecutionStatus::Failed);
    }

    #[tokio::test]
    async fn retries_record_one_failure_per_attempt_without_terminal_execution() {
        let harness = Harness::new(retry_definition());
        let execution = harness.start("retry").await;

        let first = harness.one_task(&execution, "flaky").await;
        assert!(harness.fail(&first).await);

        let events = harness.events(&execution).await;
        assert_eq!(
            events
                .iter()
                .filter(|event| event.kind() == EventKind::TaskFailed)
                .count(),
            1
        );
        assert!(
            !events.iter().any(|event| matches!(
                event.kind(),
                EventKind::ExecutionCompleted | EventKind::ExecutionFailed
            )),
            "retry budget remains, so no terminal execution event"
        );

        let second = harness.one_task(&execution, "flaky").await;
        assert!(harness.fail(&second).await);

        let events = harness.events(&execution).await;
        let failures: Vec<&durable::ExecutionEvent> = events
            .iter()
            .filter(|event| event.kind() == EventKind::TaskFailed)
            .collect();
        assert_eq!(failures.len(), 2);
        let attempts: Vec<i64> = failures
            .iter()
            .map(|event| event.payload()["attempt"].as_i64().expect("attempt"))
            .collect();
        assert_eq!(attempts, vec![0, 1]);
        assert_eq!(
            events.last().map(durable::ExecutionEvent::kind),
            Some(EventKind::ExecutionFailed)
        );

        let state = harness.engine.resume(&execution).await.expect("resume");
        assert_eq!(state.status(), DurableExecutionStatus::Failed);
        assert_eq!(state.failed(), 2);
    }

    #[tokio::test]
    async fn resume_unknown_execution_is_not_found() {
        let harness = Harness::new(linear_definition());
        let unknown = uuid::Uuid::now_v7().to_string();

        let error = harness
            .engine
            .resume(&unknown)
            .await
            .expect_err("unknown execution must not resume");

        assert_eq!(error.kind(), ErrorKind::NotFound);
    }
}
