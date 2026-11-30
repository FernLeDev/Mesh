use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use thiserror::Error;

mod wasi;
pub use wasi::{ExecutionError, WasmOutput, WasmtimeRunner, MAX_CAPTURED_OUTPUT_BYTES};

pub const MAX_MODULE_BYTES: u64 = 256 * 1024 * 1024;
pub const MAX_MEMORY_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const MAX_FUEL: u64 = 10_000_000_000;
pub const MAX_TIMEOUT_MS: u64 = 60 * 60 * 1000;
pub const MAX_INPUTS: usize = 1024;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkloadManifest {
    pub version: u16,
    pub name: String,
    pub entrypoint: String,
    pub module_hash: String,
    pub input_hashes: Vec<String>,
    pub memory_limit_bytes: u64,
    pub fuel_limit: u64,
    pub timeout_ms: u64,
    pub permissions: Vec<Permission>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    /// Allows reading only the input objects explicitly named by their content hash.
    ReadInputs,
    /// Allows writing output objects to the caller-provided output directory.
    WriteOutputs,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SignedWorkload {
    pub manifest: WorkloadManifest,
    pub signer_public_key: [u8; 32],
    pub signature: Vec<u8>,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum WorkloadError {
    #[error("unsupported workload manifest version {0}")]
    UnsupportedVersion(u16),
    #[error("workload name must be 1-128 ASCII letters, digits, '-', '_' or '.'")]
    InvalidName,
    #[error("invalid entrypoint")]
    InvalidEntrypoint,
    #[error("{0} must be a 64-character lowercase BLAKE3 hex digest")]
    InvalidDigest(&'static str),
    #[error("workload input count exceeds the maximum of {MAX_INPUTS}")]
    TooManyInputs,
    #[error("resource limits must be non-zero and no greater than the supported maximum")]
    InvalidLimits,
    #[error("duplicate workload permissions are not allowed")]
    DuplicatePermission,
    #[error("manifest encoding failed: {0}")]
    Encoding(String),
    #[error("invalid signer public key")]
    InvalidPublicKey,
    #[error("workload signature verification failed")]
    InvalidSignature,
}

impl WorkloadManifest {
    pub fn validate(&self) -> Result<(), WorkloadError> {
        if self.version != 1 {
            return Err(WorkloadError::UnsupportedVersion(self.version));
        }
        if self.name.is_empty()
            || self.name.len() > 128
            || !self.name.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
            })
        {
            return Err(WorkloadError::InvalidName);
        }
        if self.entrypoint.is_empty()
            || self.entrypoint.len() > 128
            || !self
                .entrypoint
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
        {
            return Err(WorkloadError::InvalidEntrypoint);
        }
        validate_digest("module hash", &self.module_hash)?;
        if self.input_hashes.len() > MAX_INPUTS {
            return Err(WorkloadError::TooManyInputs);
        }
        for hash in &self.input_hashes {
            validate_digest("input hash", hash)?;
        }
        if self.memory_limit_bytes == 0
            || self.memory_limit_bytes > MAX_MEMORY_BYTES
            || self.fuel_limit == 0
            || self.fuel_limit > MAX_FUEL
            || self.timeout_ms == 0
            || self.timeout_ms > MAX_TIMEOUT_MS
        {
            return Err(WorkloadError::InvalidLimits);
        }
        let mut permissions = self.permissions.clone();
        permissions.sort_by_key(|permission| match permission {
            Permission::ReadInputs => 0,
            Permission::WriteOutputs => 1,
        });
        permissions.dedup();
        if permissions.len() != self.permissions.len() {
            return Err(WorkloadError::DuplicatePermission);
        }
        Ok(())
    }

    fn signing_bytes(&self) -> Result<Vec<u8>, WorkloadError> {
        serde_json::to_vec(self).map_err(|error| WorkloadError::Encoding(error.to_string()))
    }

    pub fn sign(&self, key: &SigningKey) -> Result<SignedWorkload, WorkloadError> {
        self.validate()?;
        let signature = key.sign(&self.signing_bytes()?);
        Ok(SignedWorkload {
            manifest: self.clone(),
            signer_public_key: key.verifying_key().to_bytes(),
            signature: signature.to_bytes().to_vec(),
        })
    }
}

impl SignedWorkload {
    pub fn verify(&self) -> Result<VerifyingKey, WorkloadError> {
        self.manifest.validate()?;
        let public_key = VerifyingKey::from_bytes(&self.signer_public_key)
            .map_err(|_| WorkloadError::InvalidPublicKey)?;
        let signature_bytes: [u8; 64] = self
            .signature
            .as_slice()
            .try_into()
            .map_err(|_| WorkloadError::InvalidSignature)?;
        let signature = Signature::from_bytes(&signature_bytes);
        public_key
            .verify(&self.manifest.signing_bytes()?, &signature)
            .map_err(|_| WorkloadError::InvalidSignature)?;
        Ok(public_key)
    }
}

/// Computes the BLAKE3 content address used to identify an immutable object.
pub fn content_hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// Checks both the declared content address and an explicit size ceiling before use.
pub fn verify_content(expected_hash: &str, bytes: &[u8], max_bytes: u64) -> bool {
    bytes.len() as u64 <= max_bytes && content_hash(bytes) == expected_hash
}

/// Verifies a WebAssembly module's content address and applies the ingestion cap.
pub fn verify_module(expected_hash: &str, bytes: &[u8]) -> bool {
    verify_content(expected_hash, bytes, MAX_MODULE_BYTES)
}

fn validate_digest(field: &'static str, value: &str) -> Result<(), WorkloadError> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(WorkloadError::InvalidDigest(field));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(module: &[u8]) -> WorkloadManifest {
        WorkloadManifest {
            version: 1,
            name: "hello-world".into(),
            entrypoint: "_start".into(),
            module_hash: content_hash(module),
            input_hashes: vec![],
            memory_limit_bytes: 64 * 1024 * 1024,
            fuel_limit: 1_000_000,
            timeout_ms: 30_000,
            permissions: vec![],
        }
    }

    #[test]
    fn signed_manifest_is_verified_and_tampering_is_rejected() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let signed = manifest(b"wasm module").sign(&key).unwrap();
        let encoded = serde_json::to_vec(&signed).unwrap();
        let signed: SignedWorkload = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(signed.verify().unwrap(), key.verifying_key());

        let mut tampered = signed;
        tampered.manifest.timeout_ms += 1;
        assert_eq!(tampered.verify().unwrap_err(), WorkloadError::InvalidSignature);
    }

    #[test]
    fn invalid_limits_and_hashes_are_rejected() {
        let mut workload = manifest(b"module");
        workload.fuel_limit = MAX_FUEL + 1;
        assert_eq!(workload.validate().unwrap_err(), WorkloadError::InvalidLimits);
        workload.fuel_limit = 1;
        workload.module_hash.push('g');
        assert_eq!(workload.validate().unwrap_err(), WorkloadError::InvalidDigest("module hash"));
    }

    #[test]
    fn content_address_checks_hash_and_size() {
        let bytes = b"immutable data";
        let hash = content_hash(bytes);
        assert!(verify_content(&hash, bytes, bytes.len() as u64));
        assert!(!verify_content(&hash, bytes, (bytes.len() - 1) as u64));
        assert!(!verify_content(&content_hash(b"other"), bytes, 1024));
        assert!(verify_module(&content_hash(b"module"), b"module"));
    }
}
