# MESH

MESH is an open-source project for decentralised, resource-aware computing across independently operated computers. No central coordinator is required by the target architecture. This repository contains the Phase 1 local foundation and an unverified first cut of Phase 2 LAN networking. Peer discovery and remote workload execution have not passed the project acceptance tests.

## Current implementation

- Rust workspace: `mesh-core`, `mesh-identity`, `mesh-monitor`, `mesh-network`, `mesh-runtime`, `mesh-node`, and the `mesh` CLI.
- `mesh-runtime` validates signed, bounded workload manifests and BLAKE3 content addresses, and can run a local WASI Preview 1 module with Wasmtime fuel, guest-memory/table/instance limits, guest-execution wall-clock interruption, and bounded stdout/stderr capture. It currently rejects workloads with declared inputs or permissions; peer transfer and cross-host execution are not implemented.
- Locally generated Ed25519 identity, persisted per data directory and converted to a native libp2p PeerId.
- Host-local CPU and memory sample.
- SQLite task-record persistence and validated lifecycle states.
- First-cut networking command with mDNS discovery, Kademlia routing, identify, QUIC, and TCP/Noise transports.
- Web control-panel views for network, tasks, resources, architecture, roadmap, and local settings.

The web preview is not connected to a running node. The Rust workspace tests pass on Linux; multi-host peer discovery and cross-platform builds remain unverified. The WASI runner is local-only and is not yet connected to a peer task protocol or distributed transfer. The control panel does not fabricate peer counts, host capacity, or task activity.

## CLI

With Rust and Cargo installed, run from the repository root:

```sh
cargo run -p mesh-cli -- status
cargo run -p mesh-cli -- identity
cargo run -p mesh-cli -- resources
cargo run -p mesh-cli -- network
cargo run -p mesh-cli -- peers
cargo run -p mesh-cli -- tasks
cargo test --workspace
```

Set `MESH_DATA_DIR` to choose the local identity and SQLite state directory. The identity file is created with owner-only permissions on Unix and is never printed by the CLI. Keep it backed up securely; losing it creates a new node identity.

## Architecture and roadmap

- [Architecture overview](docs/architecture/overview.md)
- [Milestones and acceptance criteria](docs/architecture/roadmap.md)

## Security status

`mesh network` is a first-cut peer discovery service, not a production-ready distributed compute service. It listens on wildcard IPv4 TCP and QUIC interfaces; use host firewall rules and trusted LANs while evaluating it. QUIC authenticates with its TLS-based libp2p transport, while TCP uses Noise. Multi-host behavior has not been verified. No peer task protocol, remote WASM execution, contribution limits, daemon API, allow/deny policy, or bootstrap network is provided.
