use crate::{
    content_hash, verify_module, Permission, SignedWorkload, WorkloadError, MAX_MODULE_BYTES,
};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Mutex,
    },
    thread,
    time::Duration,
};
use thiserror::Error;
use wasmtime::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{p1::WasiP1Ctx, p2::pipe::MemoryOutputPipe, WasiCtx};

pub const MAX_CAPTURED_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum ExecutionError {
    #[error(transparent)]
    InvalidWorkload(#[from] WorkloadError),
    #[error("module is larger than {MAX_MODULE_BYTES} bytes or its BLAKE3 hash does not match")]
    InvalidModule,
    #[error("this runner currently accepts workloads with no declared inputs or host permissions")]
    UnsupportedCapabilities,
    #[error("WebAssembly execution exceeded its wall-clock deadline")]
    TimedOut,
    #[error("Wasmtime error: {0}")]
    Runtime(String),
    #[error("the runtime execution lock was poisoned")]
    LockPoisoned,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WasmOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub stdout_hash: String,
    pub stderr_hash: String,
}

struct RuntimeState {
    wasi: WasiP1Ctx,
    limits: StoreLimits,
}

/// Executes one WASI Preview 1 module at a time with no inherited host capabilities.
///
/// A runner serializes execution because epoch interruption advances an engine-wide
/// counter. Separate runner instances have independent engines and deadlines.
pub struct WasmtimeRunner {
    engine: Engine,
    execution_lock: Mutex<()>,
}

impl WasmtimeRunner {
    pub fn new() -> Result<Self, ExecutionError> {
        let mut config = Config::new();
        config.consume_fuel(true);
        config.epoch_interruption(true);
        let engine = Engine::new(&config).map_err(runtime_error)?;
        Ok(Self {
            engine,
            execution_lock: Mutex::new(()),
        })
    }

    /// The wall-clock deadline covers instantiation and guest execution, not module compilation.
    pub fn execute(
        &self,
        workload: &SignedWorkload,
        wasm_bytes: &[u8],
    ) -> Result<WasmOutput, ExecutionError> {
        let _execution_guard = self
            .execution_lock
            .lock()
            .map_err(|_| ExecutionError::LockPoisoned)?;

        workload.verify()?;
        if !verify_module(&workload.manifest.module_hash, wasm_bytes) {
            return Err(ExecutionError::InvalidModule);
        }
        if !workload.manifest.input_hashes.is_empty()
            || workload.manifest.permissions.iter().any(|permission| {
                matches!(
                    permission,
                    Permission::ReadInputs | Permission::WriteOutputs
                )
            })
        {
            return Err(ExecutionError::UnsupportedCapabilities);
        }

        let memory_limit = usize::try_from(workload.manifest.memory_limit_bytes).map_err(|_| {
            ExecutionError::Runtime("memory limit does not fit this platform".into())
        })?;
        let module = Module::from_binary(&self.engine, wasm_bytes).map_err(runtime_error)?;
        let stdout = MemoryOutputPipe::new(MAX_CAPTURED_OUTPUT_BYTES);
        let stderr = MemoryOutputPipe::new(MAX_CAPTURED_OUTPUT_BYTES);
        let wasi = WasiCtx::builder()
            .stdout(stdout.clone())
            .stderr(stderr.clone())
            .build_p1();
        let limits = StoreLimitsBuilder::new()
            .memory_size(memory_limit)
            .instances(1)
            .memories(1)
            .tables(4)
            .table_elements(10_000)
            .build();
        let mut store = Store::new(&self.engine, RuntimeState { wasi, limits });
        store.limiter(|state| &mut state.limits);
        store
            .set_fuel(workload.manifest.fuel_limit)
            .map_err(runtime_error)?;
        store.set_epoch_deadline(1);

        let mut linker = Linker::new(&self.engine);
        wasmtime_wasi::p1::add_to_linker_sync(&mut linker, |state: &mut RuntimeState| {
            &mut state.wasi
        })
        .map_err(runtime_error)?;

        let (cancel_timer, timer_cancelled) = mpsc::channel();
        let timed_out = std::sync::Arc::new(AtomicBool::new(false));
        let timer_timed_out = std::sync::Arc::clone(&timed_out);
        let engine = self.engine.clone();
        let timeout = Duration::from_millis(workload.manifest.timeout_ms);
        let timer = thread::spawn(move || {
            if timer_cancelled.recv_timeout(timeout).is_err() {
                timer_timed_out.store(true, Ordering::Release);
                engine.increment_epoch();
            }
        });

        let execution_result = (|| {
            let instance = linker
                .instantiate(&mut store, &module)
                .map_err(runtime_error)?;
            let entrypoint = instance
                .get_typed_func::<(), ()>(&mut store, &workload.manifest.entrypoint)
                .map_err(runtime_error)?;
            entrypoint.call(&mut store, ()).map_err(runtime_error)
        })();

        let _ = cancel_timer.send(());
        timer
            .join()
            .map_err(|_| ExecutionError::Runtime("deadline monitor panicked".into()))?;
        if timed_out.load(Ordering::Acquire) {
            return Err(ExecutionError::TimedOut);
        }
        execution_result?;

        let stdout = stdout.contents().to_vec();
        let stderr = stderr.contents().to_vec();
        Ok(WasmOutput {
            stdout_hash: content_hash(&stdout),
            stderr_hash: content_hash(&stderr),
            stdout,
            stderr,
        })
    }
}

fn runtime_error(error: impl std::fmt::Display) -> ExecutionError {
    ExecutionError::Runtime(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{content_hash, WorkloadManifest};
    use ed25519_dalek::SigningKey;

    fn signed_workload(module: &[u8], timeout_ms: u64, fuel_limit: u64) -> SignedWorkload {
        WorkloadManifest {
            version: 1,
            name: "wasi-test".into(),
            entrypoint: "_start".into(),
            module_hash: content_hash(module),
            input_hashes: Vec::new(),
            memory_limit_bytes: 64 * 1024 * 1024,
            fuel_limit,
            timeout_ms,
            permissions: Vec::new(),
        }
        .sign(&SigningKey::from_bytes(&[11; 32]))
        .unwrap()
    }

    #[test]
    fn captures_wasi_stdout_without_inheriting_host_stdio() {
        let module = wat::parse_str(
            r#"(module
                (import "wasi_snapshot_preview1" "fd_write"
                    (func $fd_write (param i32 i32 i32 i32) (result i32)))
                (memory (export "memory") 1)
                (data (i32.const 0) "MESH")
                (func (export "_start")
                    (i32.store (i32.const 8) (i32.const 0))
                    (i32.store (i32.const 12) (i32.const 4))
                    (drop (call $fd_write (i32.const 1) (i32.const 8)
                        (i32.const 1) (i32.const 16)))))"#,
        )
        .unwrap();
        let workload = signed_workload(&module, 2_000, 1_000_000);
        let output = WasmtimeRunner::new()
            .unwrap()
            .execute(&workload, &module)
            .unwrap();
        assert_eq!(output.stdout, b"MESH");
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout_hash, content_hash(b"MESH"));
    }

    #[test]
    fn rejects_a_module_that_does_not_match_the_signed_manifest() {
        let module = wat::parse_str("(module (func (export \"_start\")))").unwrap();
        let workload = signed_workload(&module, 2_000, 1_000_000);
        let other = wat::parse_str("(module)").unwrap();
        assert!(matches!(
            WasmtimeRunner::new().unwrap().execute(&workload, &other),
            Err(ExecutionError::InvalidModule)
        ));
    }

    #[test]
    fn traps_when_the_guest_exhausts_its_fuel_budget() {
        let module =
            wat::parse_str("(module (func (export \"_start\") (loop $again br $again)))").unwrap();
        let workload = signed_workload(&module, 2_000, 100);
        assert!(matches!(
            WasmtimeRunner::new().unwrap().execute(&workload, &module),
            Err(ExecutionError::Runtime(_))
        ));
    }

    #[test]
    fn interrupts_a_non_terminating_module_at_its_deadline() {
        let module =
            wat::parse_str("(module (func (export \"_start\") (loop $again br $again)))").unwrap();
        let workload = signed_workload(&module, 50, 10_000_000_000);
        assert!(matches!(
            WasmtimeRunner::new().unwrap().execute(&workload, &module),
            Err(ExecutionError::TimedOut)
        ));
    }
}
