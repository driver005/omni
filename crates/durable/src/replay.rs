use errors::AppError;

use crate::{EventKind, ExecutionEvent, ExecutionState, ExecutionStatus};

/// Deterministic fold that rebuilds [`ExecutionState`] from an execution history.
///
/// The fold rejects anything a real engine could not produce: a sequence gap, a duplicate, an
/// out-of-order list, a task completion with nothing scheduled, or any event after a terminal
/// event.
#[derive(Debug, Clone, Copy, Default)]
pub struct Replay;

impl Replay {
    /// Folds `events` in order, requiring sequences `1..=n`.
    pub fn fold(events: &[ExecutionEvent]) -> Result<ExecutionState, AppError> {
        let mut status = ExecutionStatus::Running;
        let mut started = false;
        let mut scheduled = 0usize;
        let mut completed = 0usize;
        let mut failed = 0usize;
        let mut signals = 0usize;
        let mut timers_pending = 0usize;
        let mut children_pending = 0usize;

        for (index, event) in events.iter().enumerate() {
            let expected = i64::try_from(index + 1)
                .map_err(|_| AppError::conflict("execution history is too long"))?;
            if event.sequence() != expected {
                return Err(AppError::conflict(format!(
                    "execution history expected sequence {expected}, found {}",
                    event.sequence()
                )));
            }
            if status.is_terminal() {
                return Err(AppError::conflict(format!(
                    "execution event {} appears after a terminal event",
                    event.sequence()
                )));
            }
            if event.kind() != EventKind::ExecutionStarted && !started {
                return Err(AppError::conflict(format!(
                    "execution event {} appears before EXECUTION_STARTED",
                    event.sequence()
                )));
            }

            match event.kind() {
                EventKind::ExecutionStarted => {
                    if started {
                        return Err(AppError::conflict("duplicate EXECUTION_STARTED event"));
                    }
                    started = true;
                }
                EventKind::TaskScheduled => scheduled += 1,
                EventKind::TaskCompleted => {
                    if completed >= scheduled {
                        return Err(AppError::conflict(format!(
                            "TASK_COMPLETED at sequence {} without a scheduled task",
                            event.sequence()
                        )));
                    }
                    completed += 1;
                }
                EventKind::TaskFailed => failed += 1,
                EventKind::BranchChosen => {}
                EventKind::TimerStarted => timers_pending += 1,
                EventKind::TimerFired => {
                    if timers_pending == 0 {
                        return Err(AppError::conflict(format!(
                            "TIMER_FIRED at sequence {} without an armed timer",
                            event.sequence()
                        )));
                    }
                    timers_pending -= 1;
                }
                EventKind::SignalReceived => signals += 1,
                EventKind::ChildWorkflowStarted => children_pending += 1,
                EventKind::ChildWorkflowCompleted => {
                    if children_pending == 0 {
                        return Err(AppError::conflict(format!(
                            "CHILD_WORKFLOW_COMPLETED at sequence {} without a started child",
                            event.sequence()
                        )));
                    }
                    children_pending -= 1;
                }
                EventKind::ContinueAsNew => status = ExecutionStatus::Completed,
                EventKind::ExecutionCompleted => status = ExecutionStatus::Completed,
                EventKind::ExecutionFailed => status = ExecutionStatus::Failed,
            }
        }

        let next_sequence = i64::try_from(events.len())
            .map_err(|_| AppError::conflict("execution history is too long"))?
            .saturating_add(1);

        Ok(ExecutionState::builder()
            .status(status)
            .next_sequence(next_sequence)
            .scheduled(scheduled)
            .completed(completed)
            .failed(failed)
            .signals(signals)
            .timers_pending(timers_pending)
            .children_pending(children_pending)
            .build())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::Replay;
    use crate::{EventKind, ExecutionEvent, ExecutionStatus};

    fn event(sequence: i64, kind: EventKind) -> ExecutionEvent {
        ExecutionEvent::builder()
            .execution_id(Uuid::from_u128(1))
            .sequence(sequence)
            .kind(kind)
            .build()
            .expect("event builds")
    }

    fn history(kinds: &[EventKind]) -> Vec<ExecutionEvent> {
        kinds
            .iter()
            .enumerate()
            .map(|(index, kind)| {
                let sequence = i64::try_from(index).expect("index fits") + 1;
                event(sequence, *kind)
            })
            .collect()
    }

    #[test]
    fn folds_a_history_covering_every_kind() {
        let events = history(&[
            EventKind::ExecutionStarted,
            EventKind::TaskScheduled,
            EventKind::BranchChosen,
            EventKind::TimerStarted,
            EventKind::TimerFired,
            EventKind::SignalReceived,
            EventKind::ChildWorkflowStarted,
            EventKind::ChildWorkflowCompleted,
            EventKind::TaskCompleted,
            EventKind::TaskScheduled,
            EventKind::TaskFailed,
            EventKind::ContinueAsNew,
        ]);

        let state = Replay::fold(&events).expect("history folds");

        assert_eq!(state.status(), ExecutionStatus::Completed);
        assert_eq!(state.next_sequence(), 13);
        assert_eq!(state.scheduled(), 2);
        assert_eq!(state.completed(), 1);
        assert_eq!(state.failed(), 1);
        assert_eq!(state.signals(), 1);
        assert_eq!(state.timers_pending(), 0);
        assert_eq!(state.children_pending(), 0);
        assert!(state.is_terminal());
    }

    #[test]
    fn timer_fire_without_an_armed_timer_is_rejected() {
        let events = history(&[EventKind::ExecutionStarted, EventKind::TimerFired]);
        let error = Replay::fold(&events).expect_err("unanchored timer");
        assert!(error.to_string().contains("without an armed timer"));
    }

    #[test]
    fn child_completion_without_a_started_child_is_rejected() {
        let events = history(&[
            EventKind::ExecutionStarted,
            EventKind::ChildWorkflowCompleted,
        ]);
        let error = Replay::fold(&events).expect_err("orphan child completion");
        assert!(error.to_string().contains("without a started child"));
    }

    #[test]
    fn pending_timers_and_children_survive_an_unfinished_history() {
        let events = history(&[
            EventKind::ExecutionStarted,
            EventKind::TimerStarted,
            EventKind::SignalReceived,
            EventKind::ChildWorkflowStarted,
        ]);
        let state = Replay::fold(&events).expect("running history");
        assert_eq!(state.status(), ExecutionStatus::Running);
        assert_eq!(state.timers_pending(), 1);
        assert_eq!(state.children_pending(), 1);
        assert_eq!(state.signals(), 1);
    }

    #[test]
    fn empty_history_is_a_running_execution() {
        let state = Replay::fold(&[]).expect("empty history folds");

        assert_eq!(state.status(), ExecutionStatus::Running);
        assert_eq!(state.next_sequence(), 1);
        assert_eq!(state.scheduled(), 0);
        assert_eq!(state.completed(), 0);
        assert_eq!(state.failed(), 0);
    }

    #[test]
    fn rejects_a_sequence_gap() {
        let events = vec![
            event(1, EventKind::ExecutionStarted),
            event(3, EventKind::TaskScheduled),
        ];

        let error = Replay::fold(&events).expect_err("gap must be rejected");

        assert!(error.to_string().contains("expected sequence 2"));
    }

    #[test]
    fn rejects_a_duplicate_sequence() {
        let events = vec![
            event(1, EventKind::ExecutionStarted),
            event(2, EventKind::TaskScheduled),
            event(2, EventKind::TaskCompleted),
        ];

        let error = Replay::fold(&events).expect_err("duplicate must be rejected");

        assert!(error.to_string().contains("expected sequence 3"));
    }

    #[test]
    fn rejects_an_out_of_order_list() {
        let events = vec![
            event(2, EventKind::TaskScheduled),
            event(1, EventKind::ExecutionStarted),
        ];

        let error = Replay::fold(&events).expect_err("out-of-order list must be rejected");

        assert!(error.to_string().contains("expected sequence 1"));
    }

    #[test]
    fn rejects_events_after_a_terminal_event() {
        let events = vec![
            event(1, EventKind::ExecutionStarted),
            event(2, EventKind::ExecutionCompleted),
            event(3, EventKind::TaskScheduled),
        ];

        let error = Replay::fold(&events).expect_err("post-terminal event must be rejected");

        assert!(error.to_string().contains("after a terminal event"));
    }

    #[test]
    fn rejects_completion_without_a_scheduled_task() {
        let events = vec![
            event(1, EventKind::ExecutionStarted),
            event(2, EventKind::TaskCompleted),
        ];

        let error = Replay::fold(&events).expect_err("unscheduled completion must be rejected");

        assert!(error.to_string().contains("without a scheduled task"));
    }

    #[test]
    fn rejects_a_second_execution_started() {
        let events = vec![
            event(1, EventKind::ExecutionStarted),
            event(2, EventKind::ExecutionStarted),
        ];

        let error = Replay::fold(&events).expect_err("second start must be rejected");

        assert!(error.to_string().contains("duplicate EXECUTION_STARTED"));
    }

    #[test]
    fn rejects_events_before_execution_started() {
        let events = vec![event(1, EventKind::TaskScheduled)];

        let error = Replay::fold(&events).expect_err("pre-start event must be rejected");

        assert!(error.to_string().contains("before EXECUTION_STARTED"));
    }
}
