# Distributed Background Computation Network (DBCN) – Host Daemon

The DBCN host daemon orchestrates secure background workloads on contributor machines. It continuously evaluates host resources, schedules work fetched from the DBCN control plane, executes sandboxed containers, and reports telemetry and task results back to the network. The full technical specification lives in `docs/DBCN_DOCS.md`, and this repository implements that spec in Rust.

Note: This program has not been tested for functionality and code is 100% AI generated. Use at your own risk. The associated server program does not exist. Development on this project has been discontinued.

## Highlights

- **Resource-aware scheduling** – `core::resource` samples CPU, memory, IO, thermal and user-activity data, then feeds budgets into the scheduler to keep the daemon unobtrusive.
- **Deterministic task lifecycle** – `core::task` enforces admission, queueing, critical sections, checkpoints, and retries exactly as defined in the spec.
- **Secure execution path** – Templates are integrity-checked, containers run with isolation hooks, and all progress/result envelopes are signed via `security` providers.
- **Configurable networking** – `foreign::*` handles protocol serialization, transport, and backoff policies with selectable JSON/CBOR formats.
- **Telemetry & state management** – The daemon shares internal health snapshots with both local observers and the remote control plane.

## Repository layout

```
├── src/
│   ├── app/            # Bootstrap, config parsing, process lifecycle
│   ├── core/           # Scheduler, controller loops, models, containers
│   ├── foreign/        # Wire protocol, networking session/transport
│   ├── local/          # Storage backend, paging, platform integration
│   ├── security/       # Crypto primitives and key management
│   └── test_support/   # Mocks used in unit/integration tests
├── docs/               # Authoritative architecture/specification
├── tests/              # Integration tests (run with `cargo test`)
└── .github/            # CI workflows, issue/PR templates
```

## Getting started

1. Install the Rust toolchain (`rustup install stable`).
2. Clone this repo and ensure subcommands are available:
   ```bash
   git clone <repo>
   cd DBCN
   rustc --version
   cargo --version
   ```
3. Build and run tests locally:
   ```bash
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --all-targets
   ```
4. Inspect or adjust runtime configuration via `app::config`. Defaults are documented in `docs/DBCN_DOCS.md` and mirrored in the JSON structure expected by the daemon (`config/host.json` in production deployments).

## Configuration cheatsheet

| Section                | Purpose                                                                          |
|------------------------|----------------------------------------------------------------------------------|
| `general`              | Daemon enable/disable guard, log level                                           |
| `network`              | Server URL, fetch/heartbeat cadence, protocol format                             |
| `storage`              | Paths rooted inside `dbcn_root/` (payloads, checkpoints, containers, temp data)  |
| `resource`             | Sampling interval, CPU/memory/IO caps, burst thresholds                          |
| `security`             | Hash/signature/encryption algorithms, key store path, encryption flags           |
| `container`            | Concurrency limits and default sandbox/network policies                          |
| `telemetry`            | On/off switch, cadence, log preferences                                          |
| `task_queue`           | Pending queue sizing, retry allowance                                            |
| `checkpoint`           | Enable flag, max count per task, interval seconds                                |

Refer to `docs/DBCN_DOCS.md` for field-by-field definitions and lifecycle diagrams.

## Development workflow

- **Read the spec first** – `docs/README_FOR_CODEGEN.md` and `docs/DBCN_DOCS.md` define interfaces, modules, and invariants. Any change must honor those contracts.
- **Tests are mandatory** – Add or update unit/integration tests alongside code changes. Use mocks from `src/test_support` to exercise core logic without touching the network or filesystem.
- **CI expectations** – Pull requests must pass `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test --workspace --all-targets`. GitHub Actions mirrors this flow.
- **Safety & security** – Never bypass the container sandbox or cryptographic checks. If you need new capabilities, extend the spec first.

## Additional resources

- [`docs/DBCN_DOCS.md`](docs/DBCN_DOCS.md): End-to-end architecture, workflows, data models.
- [`docs/README_FOR_CODEGEN.md`](docs/README_FOR_CODEGEN.md): Generation rules and module ordering.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): Contribution process and expectations.
- [`SECURITY.md`](SECURITY.md): Vulnerability disclosure policy.
