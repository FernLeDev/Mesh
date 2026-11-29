use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Pending,
    Scheduled,
    Assigned,
    Accepted,
    Running,
    Completed,
    Failed,
    Cancelled,
    Retrying,
}

#[derive(Debug, Error, Eq, PartialEq)]
#[error("invalid task transition: {from:?} -> {to:?}")]
pub struct InvalidTransition { from: TaskState, to: TaskState }

impl TaskState {
    pub fn can_transition_to(self, next: Self) -> bool {
        use TaskState::*;
        matches!((self, next),
            (Pending, Scheduled | Cancelled) |
            (Scheduled, Assigned | Retrying | Cancelled) |
            (Assigned, Accepted | Retrying | Failed | Cancelled) |
            (Accepted, Running | Retrying | Failed | Cancelled) |
            (Running, Completed | Failed | Retrying | Cancelled) |
            (Failed, Retrying) |
            (Retrying, Scheduled | Cancelled)
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TaskRecord {
    pub id: Uuid,
    pub state: TaskState,
    pub attempt: u32,
}

impl TaskRecord {
    pub fn new() -> Self {
        Self { id: Uuid::new_v4(), state: TaskState::Pending, attempt: 0 }
    }

    pub fn transition(&mut self, next: TaskState) -> Result<(), InvalidTransition> {
        if !self.state.can_transition_to(next) {
            return Err(InvalidTransition { from: self.state, to: next });
        }
        if next == TaskState::Retrying {
            self.attempt += 1;
        }
        self.state = next;
        Ok(())
    }
}

impl Default for TaskRecord {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_lifecycle_retries_without_accepting_invalid_edges() {
        let mut task = TaskRecord::new();
        assert_eq!(task.state, TaskState::Pending);
        task.transition(TaskState::Scheduled).unwrap();
        task.transition(TaskState::Assigned).unwrap();
        task.transition(TaskState::Accepted).unwrap();
        task.transition(TaskState::Running).unwrap();
        task.transition(TaskState::Retrying).unwrap();
        assert_eq!(task.attempt, 1);
        task.transition(TaskState::Scheduled).unwrap();
        assert!(task.transition(TaskState::Completed).is_err());
    }
}
