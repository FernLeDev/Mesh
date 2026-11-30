use ed25519_dalek::{SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use std::{fs::{self, OpenOptions}, io::Write, path::{Path, PathBuf}};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IdentityError {
    #[error("identity file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("identity file must contain exactly 32 secret-key bytes")]
    InvalidKeyLength,
    #[error("identity file contains an invalid Ed25519 secret key")]
    InvalidKey,
}

pub struct NodeIdentity {
    signing_key: SigningKey,
    path: PathBuf,
}

impl NodeIdentity {
    pub fn load_or_create(path: impl AsRef<Path>) -> Result<Self, IdentityError> {
        let path = path.as_ref().to_path_buf();
        let signing_key = if path.exists() {
            let bytes = fs::read(&path)?;
            let secret: [u8; 32] = bytes.try_into().map_err(|_| IdentityError::InvalidKeyLength)?;
            SigningKey::from_bytes(&secret)
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let key = SigningKey::generate(&mut OsRng);
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&path)?;
            file.write_all(&key.to_bytes())?;
            file.sync_all()?;
            key
        };
        Ok(Self { signing_key, path })
    }

    pub fn peer_id(&self) -> String {
        self.libp2p_keypair().public().to_peer_id().to_string()
    }

    pub fn libp2p_keypair(&self) -> libp2p_identity::Keypair {
        libp2p_identity::Keypair::ed25519_from_bytes(self.signing_key.to_bytes())
            .expect("a 32-byte Ed25519 secret is a valid libp2p key")
    }

    pub fn public_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }

    pub fn identity_path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_stable_after_reload() {
        let dir = std::env::temp_dir().join(format!("mesh-identity-{}", std::process::id()));
        let path = dir.join("node.key");
        let first = NodeIdentity::load_or_create(&path).unwrap();
        let peer_id = first.peer_id();
        drop(first);
        let second = NodeIdentity::load_or_create(&path).unwrap();
        assert_eq!(peer_id, second.peer_id());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn concurrent_or_existing_identity_is_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("mesh-existing-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("node.key");
        let original = [7u8; 32];
        fs::write(&path, original).unwrap();
        let loaded = NodeIdentity::load_or_create(&path).unwrap();
        let expected = libp2p_identity::Keypair::ed25519_from_bytes(original)
            .unwrap()
            .public()
            .to_peer_id()
            .to_string();
        assert_eq!(loaded.peer_id(), expected);
        let _ = fs::remove_dir_all(dir);
    }
}
