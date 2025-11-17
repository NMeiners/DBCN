## Contributing to the DBCN Host Daemon

Welcome! This repository implements the Distributed Background Computation Network (DBCN) host daemon exactly as described in `docs/DBCN_DOCS.md`. Contributions are encouraged, provided they preserve the architecture and safety guarantees outlined in that spec.

### 1. Read the specification first

- **Authoritative sources**: `docs/README_FOR_CODEGEN.md` and `docs/DBCN_DOCS.md`.
- Every public API, data model, storage path, and workflow is defined there. Please reference the relevant sections in your pull request description.

### 2. Development environment

1. Install the latest stable Rust toolchain (`rustup install stable`).
2. Clone the repo and ensure `cargo`, `rustfmt`, and `clippy` are available.
3. Run the standard validation suite before opening a PR:
   ```bash
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --all-targets
   ```
4. When touching code that interacts with networking or the filesystem, add or update tests in `tests/` or `src/test_support`.

### 3. Coding guidelines

- Follow the module boundaries and dependency flow described in the spec (`main` → `app` → `core` → `{local, foreign}` → `security`).
- Avoid panics in library code; propagate errors using the existing error enums.
- Keep async code non-blocking—no synchronous filesystem or network calls inside async tasks.
- Use `serde_bytes::ByteBuf` for binary payloads to preserve protocol round-trips.
- When adding a module, update the relevant docs section or include a link in your PR.

### 4. Branching and pull requests

- Create feature branches from `main`.
- Add meaningful commit messages and keep commits focused.
- Open a pull request using `.github/PULL_REQUEST_TEMPLATE.md` and fill out every section.
- Link related issues and describe how you validated the change (manual tests, new unit tests, etc.).

### 5. Issue triage

- Use the issue templates under `.github/ISSUE_TEMPLATE`.
- Include reproduction steps, host OS, and config snippets when reporting bugs.
- Feature requests should explain the spec impact and any backwards-compatibility considerations.

### 6. Licensing and CLA

By contributing, you agree that your work will be distributed under this repository’s license (see `Cargo.toml`). A separate CLA is not required at this time.

Thank you for helping keep the DBCN host daemon safe, deterministic, and spec-compliant!
