# MESH Milestones and Acceptance Criteria

## Phase 1 — Local foundation (verification pending)
- [x] Rust workspace with explicit domain, identity, monitoring, node, and CLI crate boundaries.
- [x] Ed25519 identity generation and stable local identity across restarts.
- [x] Local CPU and memory sampling; no resource contribution is enabled by default.
- [x] Task lifecycle transition validation and unit tests.
- [x] SQLite-backed local task records with restart persistence.
- [x] CLI reports local values and distinguishes source availability from a running network or daemon.
- [ ] Build and execute Rust tests in an environment with a Rust toolchain.

Exit: workspace builds on supported platforms; identity and local state tests pass; no CLI status field fabricates peer/network values. Rust toolchain unavailable in the current workspace; this exit remains unverified.

## Phase 2 — Peer-to-peer networking (first-cut source added; verification pending)
- [ ] Add libp2p QUIC transport and TCP/Noise fallback, both bound to the persisted Ed25519 identity.
- [ ] Add mDNS discovery and Kademlia routing; bootstrap peers remain optional.
- [ ] Add bounded/versioned protocol, peer exchange, allow/deny policies and connection lifecycle events.
- [ ] Two independent hosts discover and authenticate on a LAN with no coordinator.

Exit: automated multi-node tests establish authenticated sessions with bootstrap disabled; disconnect/reconnect preserves stable identity.

## Phase 3 — Safe distributed execution (local runner unit-tested; transport pending)
- [x] Add strict versioned manifest validation, bounded resource limits, explicit permission declarations, Ed25519 signatures, and BLAKE3 content-integrity primitives in `mesh-runtime`.
- [x] Add a local Wasmtime/WASI Preview 1 runner with signed-manifest and module-hash checks, guest memory/table/instance limits, fuel, guest-execution wall-clock interruption, and bounded captured stdout/stderr.
- [ ] Add peer-to-peer chunked transfer with BLAKE3 integrity checks and resumability; provide verified workload inputs and capability grants.
- [ ] Return and verify an output from a second host.

Exit: a supplied WASM test workload completes cross-host and corrupt input/output is rejected; no native peer binaries execute.

## Phase 4 — Scheduling and recovery (first-cut local contracts added; verification pending)
- [x] Add deterministic resource eligibility filtering and peer selection, plus bounded assignment leases and deadline clipping.
- [x] Persist attempt count, fencing token, assignment peer, lease expiry, retry budget, and deadline policy; reject stale results and make same-digest result commits idempotent across restart.
- [ ] Integrate scheduler decisions with live peer capacity and task submission; add duplicate execution/result comparison policy and peer reliability observations. `LocalNode::assign_task_to_best_peer` now composes eligibility from a caller-supplied capacity snapshot with durable lease creation; the live network feed and reliability policy remain pending.

Exit: induced disconnect, timeout, partition, duplicate assignment, and daemon restart yield deterministic recoverable state without double-committing output. Rust tests are pending because the toolchain is unavailable in this workspace.

## Phase 5 — Desktop and developer API
- [ ] Ship daemon independent of UI and a permission-restricted local API.
- [ ] Build Tauri desktop views from actual daemon API responses only.
- [ ] Add manifest-driven workload submit, status, cancel, and output retrieval to CLI/API.

Exit: UI and CLI independently inspect/manage the same local node; stopped daemon is shown as unavailable, not replaced with demo metrics.

## Phase 6 — Production hardening
- [ ] Fuzz protocol/manifests; audit sandbox capabilities and key handling.
- [ ] Run network simulation, load and failure recovery suites.
- [ ] Verify resource caps and safe shutdown on Linux, macOS and Windows.
- [ ] Document threat model, installation, key backup/recovery, and operator controls.

Exit: published test results, reviewed security model, reproducible release builds, and clear supported-platform boundaries.
