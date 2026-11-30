use anyhow::Result;
use mesh_core::{TaskRecord, TaskState};
use mesh_identity::NodeIdentity;
use mesh_scheduler::{choose_peer, create_assignment, Assignment, PeerCapacity, ResourceRequest, SchedulerPolicy};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::path::{Path, PathBuf};

pub struct LocalNode {
    data_dir: PathBuf,
    identity: NodeIdentity,
}

impl LocalNode {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&data_dir)?;
        let identity = NodeIdentity::load_or_create(data_dir.join("identity.ed25519"))?;
        let node = Self { data_dir, identity };
        node.initialize_state()?;
        Ok(node)
    }

    pub fn peer_id(&self) -> String { self.identity.peer_id() }

    pub fn libp2p_keypair(&self) -> libp2p_identity::Keypair { self.identity.libp2p_keypair() }

    pub fn identity_path(&self) -> &Path { self.identity.identity_path() }

    pub fn data_dir(&self) -> &Path { &self.data_dir }

    pub fn create_local_task(&self) -> Result<TaskRecord> {
        let task = TaskRecord::new();
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO tasks (id, state, attempt) VALUES (?1, ?2, ?3)",
            params![task.id.to_string(), "pending", task.attempt],
        )?;
        Ok(task)
    }

    pub fn task_state(&self, id: &str) -> Result<Option<(String, u32)>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT state, attempt FROM tasks WHERE id = ?1")?;
        let mut rows = statement.query(params![id])?;
        match rows.next()? {
            Some(row) => Ok(Some((row.get(0)?, row.get(1)?))),
            None => Ok(None),
        }
    }

    pub fn assign_task_to_best_peer(
        &self,
        task_id: &str,
        request: &ResourceRequest,
        peers: &[PeerCapacity],
        now_ms: u64,
        policy: &SchedulerPolicy,
    ) -> Result<Assignment> {
        let peer = choose_peer(request, peers)?;
        self.claim_assignment(task_id, &peer.peer_id, now_ms, policy)
    }

    pub fn claim_assignment(
        &self,
        task_id: &str,
        peer_id: &str,
        now_ms: u64,
        policy: &SchedulerPolicy,
    ) -> Result<Assignment> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (task_state, task_attempt) = transaction.query_row(
            "SELECT state, attempt FROM tasks WHERE id = ?1",
            params![task_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?)),
        )?;
        if !matches!(task_state.as_str(), "pending" | "scheduled" | "assigned" | "retrying") {
            anyhow::bail!("task state does not allow a new assignment");
        }
        let active = transaction.query_row(
            "SELECT fence_token, lease_expires_at_ms, max_attempts, deadline_at_ms, lease_duration_ms FROM task_assignments WHERE task_id = ?1",
            params![task_id],
            |row| Ok((row.get::<_, u64>(0)?, row.get::<_, u64>(1)?, row.get::<_, u32>(2)?, row.get::<_, Option<u64>>(3)?, row.get::<_, u64>(4)?)),
        ).optional()?;
        if let Some((_, expires_at, _, _, _)) = active {
            if expires_at > now_ms {
                anyhow::bail!("task already has an active assignment lease");
            }
        }
        let max_attempts = active.map_or(policy.max_attempts, |(_, _, max_attempts, _, _)| max_attempts);
        let deadline_at_ms = active.map_or(policy.deadline_at_ms, |(_, _, _, deadline, _)| deadline);
        let lease_duration_ms = active.map_or(policy.lease_duration_ms, |(_, _, _, _, duration)| duration);
        if task_attempt >= max_attempts {
            anyhow::bail!("task exhausted its assignment attempt budget");
        }
        let previous_fence = active.map_or(0, |(fence, _, _, _, _)| fence);
        let next_fence = previous_fence
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("assignment fencing token exhausted"))?;
        let durable_policy = SchedulerPolicy { max_attempts, lease_duration_ms, deadline_at_ms };
        let assignment = create_assignment(
            peer_id.to_owned(),
            task_attempt + 1,
            next_fence,
            now_ms,
            &durable_policy,
        )?;
        transaction.execute(
            "UPDATE tasks SET state = 'assigned', attempt = ?2 WHERE id = ?1",
            params![task_id, assignment.attempt],
        )?;
        transaction.execute(
            "INSERT INTO task_assignments (task_id, peer_id, fence_token, lease_expires_at_ms, max_attempts, deadline_at_ms, lease_duration_ms, result_digest) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL) \
             ON CONFLICT(task_id) DO UPDATE SET peer_id = excluded.peer_id, fence_token = excluded.fence_token, \
             lease_expires_at_ms = excluded.lease_expires_at_ms, result_digest = NULL",
            params![task_id, assignment.peer_id, assignment.fence_token, assignment.lease_expires_at_ms, max_attempts, deadline_at_ms, lease_duration_ms],
        )?;
        transaction.commit()?;
        Ok(assignment)
    }

    pub fn commit_assignment_result(
        &self,
        task_id: &str,
        peer_id: &str,
        fence_token: u64,
        result_digest: &str,
        now_ms: u64,
    ) -> Result<bool> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = transaction.query_row(
            "SELECT peer_id, fence_token, lease_expires_at_ms, result_digest FROM task_assignments WHERE task_id = ?1",
            params![task_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, u64>(1)?, row.get::<_, u64>(2)?, row.get::<_, Option<String>>(3)?)),
        ).optional()?;
        let Some((current_peer, current_fence, expires_at, stored_digest)) = current else {
            transaction.rollback()?;
            return Ok(false);
        };
        if current_peer != peer_id || current_fence != fence_token {
            transaction.rollback()?;
            return Ok(false);
        }
        if let Some(stored_digest) = stored_digest {
            transaction.rollback()?;
            return Ok(stored_digest == result_digest);
        }
        if expires_at <= now_ms {
            transaction.rollback()?;
            return Ok(false);
        }
        transaction.execute(
            "UPDATE task_assignments SET result_digest = ?2 WHERE task_id = ?1 AND fence_token = ?3",
            params![task_id, result_digest, fence_token],
        )?;
        transaction.execute("UPDATE tasks SET state = 'completed' WHERE id = ?1", params![task_id])?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn task_count(&self) -> Result<u64> {
        let connection = self.connection()?;
        Ok(connection.query_row("SELECT COUNT(*) FROM tasks", [], |row| row.get(0))?)
    }

    pub fn tasks(&self) -> Result<Vec<(String, String, u32)>> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, state, attempt FROM tasks ORDER BY rowid DESC")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn state_store_path(&self) -> PathBuf { self.data_dir.join("mesh.sqlite3") }

    fn connection(&self) -> Result<Connection> {
        Ok(Connection::open(self.state_store_path())?)
    }

    fn initialize_state(&self) -> Result<()> {
        let connection = self.connection()?;
        connection.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS tasks (
               id TEXT PRIMARY KEY NOT NULL,
               state TEXT NOT NULL CHECK (state IN ('pending','scheduled','assigned','accepted','running','completed','failed','cancelled','retrying')),
               attempt INTEGER NOT NULL DEFAULT 0 CHECK (attempt >= 0)
             );
             CREATE TABLE IF NOT EXISTS task_assignments (
               task_id TEXT PRIMARY KEY NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
               peer_id TEXT NOT NULL,
               fence_token INTEGER NOT NULL CHECK (fence_token > 0),
               lease_expires_at_ms INTEGER NOT NULL CHECK (lease_expires_at_ms >= 0),
               max_attempts INTEGER NOT NULL CHECK (max_attempts > 0),
               deadline_at_ms INTEGER CHECK (deadline_at_ms IS NULL OR deadline_at_ms >= 0),
               lease_duration_ms INTEGER NOT NULL CHECK (lease_duration_ms > 0),
               result_digest TEXT
             );",
        )?;
        Ok(())
    }

    pub fn task_state_name(&self, id: &str) -> Result<Option<TaskState>> {
        let Some((state, _)) = self.task_state(id)? else { return Ok(None) };
        Ok(Some(match state.as_str() {
            "pending" => TaskState::Pending,
            "scheduled" => TaskState::Scheduled,
            "assigned" => TaskState::Assigned,
            "accepted" => TaskState::Accepted,
            "running" => TaskState::Running,
            "completed" => TaskState::Completed,
            "failed" => TaskState::Failed,
            "cancelled" => TaskState::Cancelled,
            "retrying" => TaskState::Retrying,
            _ => return Ok(None),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignment_fencing_survives_restart_and_rejects_stale_results() {
        let dir = std::env::temp_dir().join(format!("mesh-scheduler-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (task_id, first_fence) = {
            let node = LocalNode::open(&dir).unwrap();
            let task = node.create_local_task().unwrap();
            let task_id = task.id.to_string();
            let policy = SchedulerPolicy { max_attempts: 3, lease_duration_ms: 100, deadline_at_ms: None };
            let request = ResourceRequest { cpu_millis: 500, memory_bytes: 1024 };
            let peers = [
                PeerCapacity { peer_id: "peer-b".into(), available_cpu_millis: 1000, available_memory_bytes: 2048, online: true, allowed: true },
                PeerCapacity { peer_id: "peer-a".into(), available_cpu_millis: 1000, available_memory_bytes: 2048, online: true, allowed: true },
            ];
            let first = node.assign_task_to_best_peer(&task_id, &request, &peers, 1000, &policy).unwrap();
            assert_eq!(first.peer_id, "peer-a");
            assert!(node.claim_assignment(&task_id, "peer-b", 1050, &policy).is_err());
            (task_id, first.fence_token)
        };

        let node = LocalNode::open(&dir).unwrap();
        let policy = SchedulerPolicy { max_attempts: 3, lease_duration_ms: 100, deadline_at_ms: None };
        let second = node.claim_assignment(&task_id, "peer-b", 1100, &policy).unwrap();
        assert!(second.fence_token > first_fence);
        assert!(!node.commit_assignment_result(&task_id, "peer-a", first_fence, "stale", 1110).unwrap());
        assert!(node.commit_assignment_result(&task_id, "peer-b", second.fence_token, "blake3:result", 1110).unwrap());
        assert!(node.commit_assignment_result(&task_id, "peer-b", second.fence_token, "blake3:result", 1120).unwrap());
        assert!(!node.commit_assignment_result(&task_id, "peer-b", second.fence_token, "blake3:different", 1120).unwrap());
        assert_eq!(node.task_state(&task_id).unwrap(), Some(("completed".to_owned(), 2)));
        assert!(node.claim_assignment(&task_id, "peer-c", 1300, &policy).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn local_identity_and_task_state_survive_reopen() {
        let dir = std::env::temp_dir().join(format!("mesh-node-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (peer_id, task_id) = {
            let node = LocalNode::open(&dir).unwrap();
            let task = node.create_local_task().unwrap();
            (node.peer_id(), task.id.to_string())
        };
        let reopened = LocalNode::open(&dir).unwrap();
        assert_eq!(peer_id, reopened.peer_id());
        assert_eq!(reopened.task_state(&task_id).unwrap(), Some(("pending".to_owned(), 0)));
        assert_eq!(reopened.task_count().unwrap(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
