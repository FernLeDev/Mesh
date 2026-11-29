use anyhow::Result;
use mesh_core::{TaskRecord, TaskState};
use mesh_identity::NodeIdentity;
use rusqlite::{params, Connection};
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
