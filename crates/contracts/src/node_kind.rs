use serde::{Deserialize, Serialize};

/// Conductor-style node kinds supported by the blind DAG walker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeKind {
    Task,
    Fork,
    Join,
    Switch,
    DoWhile,
    DynamicFork,
    SubWorkflow,
    Event,
    Terminate,
}

impl NodeKind {
    /// Parses the workflow-definition representation.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "TASK" => Some(Self::Task),
            "FORK" => Some(Self::Fork),
            "JOIN" => Some(Self::Join),
            "SWITCH" => Some(Self::Switch),
            "DO_WHILE" => Some(Self::DoWhile),
            "DYNAMIC_FORK" => Some(Self::DynamicFork),
            "SUB_WORKFLOW" => Some(Self::SubWorkflow),
            "EVENT" => Some(Self::Event),
            "TERMINATE" => Some(Self::Terminate),
            _ => None,
        }
    }

    /// Whether the node waits for a worker result.
    #[must_use]
    pub fn is_executable(&self) -> bool {
        matches!(
            self,
            Self::Task | Self::Switch | Self::DoWhile | Self::DynamicFork | Self::SubWorkflow
        )
    }
}
