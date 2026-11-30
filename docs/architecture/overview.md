# MESH Architecture

## Goals and invariants

MESH is a network of independently operated nodes. A bootstrap service may help nodes find an entry point, but it must not own task state, decide assignments, or be required for an already connected network to exchange work. All peer-supplied metadata and bytes are untrusted. Native code from peers is never executed. The desktop is a client of a local daemon, not a source of truth.

Phase 1 established local identity, host sampling, task-state contracts, persistence, and CLI diagnostics. Phase 2 now has an unverified first-cut network service: mDNS discovery, Kademlia routing, identify, QUIC and TCP/Noise. The service is not daemonized, multi-host tested, or connected to the web preview; no remote execution or live network totals are implied.

## Subsystem boundaries and interfaces

| Subsystem | Owns | Initial contract |
|---|---|---|
| `mesh-core` | Stable domain types and lifecycle rules | `TaskState`, `TaskRecord`, checked transition graph |
| `mesh-identity` | Ed25519 node key and public identity | `NodeIdentity::load_or_create(path)`, public key, stable local peer identifier |
| `mesh-monitor` | Local host sampling only | `sample_local_resources() -> LocalResources` |
| `mesh-storage` (later) | Content-addressed objects and transfer | BLAKE3 object ID, chunk stream, verified cache |
| `mesh-protocol` (later) | Versioned wire envelopes and limits | bounded, versioned request/response messages |
| `mesh-network` | mDNS/Kademlia discovery, identify, and peer transport | stable libp2p identity; QUIC TLS and TCP Noise transports; LAN peers dialed on discovery |
| `mesh-scheduler` | Resource eligibility, deterministic peer choice, assignment lease policy | bounded lease and deadline calculations; durable fencing and commit checks composed by `mesh-node` |
| `mesh-runtime` | Signed manifests, content verification, and local Wasmtime/WASI Preview 1 execution | validated manifest + verified module -> bounded captured output; input transfer and cross-host execution pending |
| `mesh-node` | Local composition and durable state | local identity and SQLite task records; daemon boundary |
| `apps/cli` | Operator/developer commands | diagnostics against the local node state |
| `apps/desktop` (later) | Human-facing local control surface | local IPC/API client; no invented status data |

Crate dependencies flow inward: transport, storage, runtime, and CLI depend on domain contracts; `mesh-core` has no platform or networking dependency. `mesh-node` composes the local implementations. The desktop communicates with the daemon via a permission-restricted local API once the daemon endpoint exists.

## Trust and execution boundary

1. Generate a unique Ed25519 signing key per node and keep the secret private to the local account.
2. Authenticate transport peers before accepting protocol messages; bind claimed peer identity to the transport key.
3. Validate message versions, lengths, manifests, paths, and quotas before allocating or persisting payloads.
4. Sign canonical workload manifests; signature proves who submitted a manifest, not that its result is correct.
5. The current local runner checks the Ed25519 signature and module BLAKE3 digest, then runs WASI Preview 1 with no inherited arguments/environment, preopened files, or network sockets. It bounds guest linear memory, tables, instances, fuel, execution wall time, and captured stdout/stderr; WASI clocks and randomness remain available.
6. Input transfer and host permission grants are not implemented; the runner rejects manifests declaring inputs or permissions. A valid signature proves integrity under the claimed key, not signer authorization. Callers must apply a trust policy before execution. The wall-clock deadline does not cover synchronous module compilation, and Wasmtime currently runs in the node process; use process-level isolation and bound compilation separately before treating this as a production security boundary.
7. Do not expose host paths, secrets, environment values, unrestricted native execution, or daemon control to workload code.

## Task lifecycle

`Pending -> Scheduled -> Assigned -> Accepted -> Running -> Completed`

Failures during eligible nonterminal states transition to `Retrying` and then `Scheduled`; cancellation is allowed before terminal completion. Invalid edges are rejected by `mesh-core`. Durable assignment leases, attempt fencing, and restart reconciliation are part of scheduling/recovery work, not yet implemented by the local task-record prototype.

## Persistence and recovery

Node identity is persisted separately from SQLite task state. SQLite uses WAL and a primary key per task, with state constraints. Remote execution will need durable task inputs, assignment epoch/lease, selected peer, deadline, retry budget, and content hashes in one transactionally coherent record. Reconnect recovery must treat duplicate delivery as expected and enforce idempotency by task ID plus attempt/epoch.

## Network topology

The initial transport uses libp2p QUIC (authenticated by its TLS-based transport) and TCP with Noise, Kademlia for routing, identify, and mDNS for local discovery. `mesh network` dials peers discovered on the LAN. No bootstrap peers are configured, and the DHT store is memory-only. Bounded/versioned task protocols, signed peer records, advertised-address policy, allow/deny controls, and multi-host tests remain required before this is a supported network service.

## Resource-aware scheduling

A node first applies the owner's contribution caps and local safety reserve, then workload requirements, deadline, peer availability, measured link quality, and reliability policy. GPU requests are unschedulable until a concrete platform capability provider exists. Do not claim total network capacity from partial DHT visibility; report only the actual connected/known sample and its age.

## Observability

Local CLI output must distinguish measured host state from configured policy and remote/network state. Network state remains explicitly unavailable until the transport is running. Future daemon events should carry timestamps, task/peer identifiers, and structured failure codes while redacting secret-bearing fields.
