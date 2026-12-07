use std::collections::HashSet;

use contracts::{NodeDefinition, NodeKind, WorkflowDefinition, WorkflowEdge};

/// Adjacency view over one workflow definition.
///
/// This is the only graph knowledge the engine uses. It answers three questions: where does
/// the DAG start, what follows a node (optionally per branch), and which join will consume a
/// node's output.
pub struct DagIndex {
    definition: WorkflowDefinition,
}

impl DagIndex {
    /// Builds the index from an owned definition.
    #[must_use]
    pub fn new(definition: WorkflowDefinition) -> Self {
        Self { definition }
    }

    /// The wrapped definition.
    #[must_use]
    pub fn definition(&self) -> &WorkflowDefinition {
        &self.definition
    }

    /// Looks up a node by id.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&NodeDefinition> {
        self.definition.node(id)
    }

    /// Nodes with no incoming edge. Falls back to the first declared node for cyclic graphs.
    #[must_use]
    pub fn start_nodes(&self) -> Vec<&NodeDefinition> {
        let incoming: HashSet<&str> = self
            .definition
            .edges
            .iter()
            .map(|edge| edge.to.as_str())
            .collect();
        let roots: Vec<&NodeDefinition> = self
            .definition
            .nodes
            .iter()
            .filter(|node| !incoming.contains(node.id.as_str()))
            .collect();
        if roots.is_empty() {
            return self.definition.nodes.first().into_iter().collect();
        }
        roots
    }

    /// Successors of a node, filtered by branch index when one is given.
    #[must_use]
    pub fn successors(&self, id: &str, branch: Option<u32>) -> Vec<&WorkflowEdge> {
        self.definition.successors(id, branch)
    }

    /// First join reachable from `id` without passing through another join.
    ///
    /// Fork branches carry this id so the join can aggregate exactly the tasks feeding it.
    #[must_use]
    pub fn first_join_ahead(&self, id: &str) -> Option<String> {
        let mut visited: HashSet<&str> = HashSet::new();
        let mut frontier: Vec<&str> = self
            .successors(id, None)
            .into_iter()
            .map(|edge| edge.to.as_str())
            .collect();

        while let Some(current) = frontier.pop() {
            if !visited.insert(current) {
                continue;
            }
            if visited.len() > self.definition.nodes.len() {
                return None;
            }
            match self.node(current) {
                Some(node) if node.kind == NodeKind::Join => {
                    return Some(node.id.clone());
                }
                Some(_) => {
                    frontier.extend(
                        self.successors(current, None)
                            .into_iter()
                            .map(|edge| edge.to.as_str()),
                    );
                }
                None => {}
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use contracts::{JoinPolicy, NodeDefinition, NodeKind, WorkflowDefinition, WorkflowEdge};

    use super::DagIndex;

    fn node(id: &str, kind: NodeKind) -> NodeDefinition {
        NodeDefinition {
            id: id.to_owned(),
            kind,
            task_type: String::new(),
            recipient_key_id: String::new(),
            result_key_id: String::new(),
            branches: Vec::new(),
            join_policy: JoinPolicy::All,
            max_attempts: 1,
            timeout_ms: 0,
            max_iterations: 1,
        }
    }

    fn edge(from: &str, to: &str, branch: Option<u32>) -> WorkflowEdge {
        WorkflowEdge {
            from: from.to_owned(),
            to: to.to_owned(),
            branch_index: branch,
        }
    }

    fn diamond() -> DagIndex {
        DagIndex::new(WorkflowDefinition {
            name: "diamond".to_owned(),
            version: 1,
            nodes: vec![
                node("fork", NodeKind::Fork),
                node("a", NodeKind::Task),
                node("b", NodeKind::Task),
                node("join", NodeKind::Join),
                node("end", NodeKind::Terminate),
            ],
            edges: vec![
                edge("fork", "a", Some(0)),
                edge("fork", "b", Some(1)),
                edge("a", "join", None),
                edge("b", "join", None),
                edge("join", "end", None),
            ],
        })
    }

    #[test]
    fn start_nodes_are_the_roots() {
        let dag = diamond();
        let starts: Vec<&str> = dag
            .start_nodes()
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        assert_eq!(starts, vec!["fork"]);
    }

    #[test]
    fn successors_filter_by_branch() {
        let dag = diamond();
        let branch_one: Vec<&str> = dag
            .successors("fork", Some(1))
            .iter()
            .map(|edge| edge.to.as_str())
            .collect();
        assert_eq!(branch_one, vec!["b"]);
    }

    #[test]
    fn first_join_follows_branch_forward() {
        let dag = diamond();
        assert_eq!(dag.first_join_ahead("a").as_deref(), Some("join"));
        assert_eq!(dag.first_join_ahead("join"), None);
    }

    #[test]
    fn cyclic_graph_without_roots_falls_back_to_first_node() {
        let dag = DagIndex::new(WorkflowDefinition {
            name: "loop".to_owned(),
            version: 1,
            nodes: vec![node("a", NodeKind::Task), node("b", NodeKind::Task)],
            edges: vec![edge("a", "b", None), edge("b", "a", None)],
        });
        let starts: Vec<&str> = dag
            .start_nodes()
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        assert_eq!(starts, vec!["a"]);
    }
}
