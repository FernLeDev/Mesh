# MESH

MESH is an open-source project for decentralised, resource-aware computing across independently operated computers. No central coordinator is required by the target architecture. This repository is at the Phase 1 local-foundation stage; it does not yet provide peer networking or distributed workload execution.

## Current implementation

- Rust workspace: `mesh-core`, `mesh-identity`, `mesh-monitor`, `mesh-node`, and the `mesh` CLI.
- Locally generated Ed25519 identity, persisted per data directory.
- Host-local CPU and memory sample.
- SQLite task-record persistence and validated lifecycle states.
- CLI diagnostics that explicitly report P2P and daemon features as not implemented.

The web preview is a project overview, not a live node dashboard. It does not display fabricated peer counts, network capacity, or task activity.

## CLI

With Rust and Cargo installed, run from the repository root:

```sh
cargo run -p mesh-cli -- status
cargo run -p mesh-cli -- identity
cargo run -p mesh-cli -- resources
cargo run -p mesh-cli -- peers
cargo run -p mesh-cli -- tasks
cargo test --workspace
```

Set `MESH_DATA_DIR` to choose the local identity and SQLite state directory. The identity file is created with owner-only permissions on Unix and is never printed by the CLI. Keep it backed up securely; losing it creates a new node identity.

## Architecture and roadmap

- [Architecture overview](docs/architecture/overview.md)
- [Milestones and acceptance criteria](docs/architecture/roadmap.md)

## Security status

The code currently does not accept peer connections or execute workloads. Do not treat this phase as a distributed compute service. Remote WASM execution, transport authentication, resource contribution policy, and multi-host verification are future acceptance gates, not claims about current behavior.
