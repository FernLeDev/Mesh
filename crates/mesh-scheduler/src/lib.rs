use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ResourceRequest {
    pub cpu_millis: u64,
    pub memory_bytes: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PeerCapacity {
    pub peer_id: String,
    pub available_cpu_millis: u64,
    pub available_memory_bytes: u64,
    pub online: bool,
    pub allowed: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SchedulerPolicy {
    pub max_attempts: u32,
    pub lease_duration_ms: u64,
    pub deadline_at_ms: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Assignment {
    pub peer_id: String,
    pub attempt: u32,
    pub fence_token: u64,
    pub lease_expires_at_ms: u64,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum ScheduleError {
    #[error("lease duration and maximum attempts must be positive")]
    InvalidPolicy,
    #[error("task deadline has elapsed")]
    DeadlineElapsed,
    #[error("no eligible peer can satisfy the resource request")]
    NoEligiblePeer,
}

pub fn choose_peer<'a>(
    request: &ResourceRequest,
    peers: &'a [PeerCapacity],
) -> Result<&'a PeerCapacity, ScheduleError> {
    peers
        .iter()
        .filter(|peer| {
            peer.online
                && peer.allowed
                && peer.available_cpu_millis >= request.cpu_millis
                && peer.available_memory_bytes >= request.memory_bytes
        })
        .min_by(|left, right| left.peer_id.cmp(&right.peer_id))
        .ok_or(ScheduleError::NoEligiblePeer)
}

pub fn create_assignment(
    peer_id: String,
    attempt: u32,
    fence_token: u64,
    now_ms: u64,
    policy: &SchedulerPolicy,
) -> Result<Assignment, ScheduleError> {
    if policy.max_attempts == 0 || policy.lease_duration_ms == 0 {
        return Err(ScheduleError::InvalidPolicy);
    }
    if policy.deadline_at_ms.is_some_and(|deadline| now_ms >= deadline) {
        return Err(ScheduleError::DeadlineElapsed);
    }
    let lease_expires_at_ms = now_ms.saturating_add(policy.lease_duration_ms);
    let lease_expires_at_ms = policy
        .deadline_at_ms
        .map_or(lease_expires_at_ms, |deadline| lease_expires_at_ms.min(deadline));
    Ok(Assignment { peer_id, attempt, fence_token, lease_expires_at_ms })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_only_eligible_peers_with_deterministic_tie_breaking() {
        let peers = vec![
            PeerCapacity { peer_id: "z-peer".into(), available_cpu_millis: 1000, available_memory_bytes: 2048, online: true, allowed: true },
            PeerCapacity { peer_id: "blocked".into(), available_cpu_millis: 8000, available_memory_bytes: 8192, online: true, allowed: false },
            PeerCapacity { peer_id: "offline".into(), available_cpu_millis: 8000, available_memory_bytes: 8192, online: false, allowed: true },
            PeerCapacity { peer_id: "a-peer".into(), available_cpu_millis: 1200, available_memory_bytes: 4096, online: true, allowed: true },
        ];
        let request = ResourceRequest { cpu_millis: 500, memory_bytes: 1024 };
        assert_eq!(choose_peer(&request, &peers).unwrap().peer_id, "a-peer");
    }

    #[test]
    fn clips_lease_to_deadline_and_rejects_elapsed_deadline() {
        let policy = SchedulerPolicy { max_attempts: 3, lease_duration_ms: 500, deadline_at_ms: Some(1200) };
        let assignment = create_assignment("peer-a".into(), 1, 4, 1000, &policy).unwrap();
        assert_eq!(assignment.lease_expires_at_ms, 1200);
        assert_eq!(create_assignment("peer-a".into(), 1, 4, 1200, &policy), Err(ScheduleError::DeadlineElapsed));
    }
}
