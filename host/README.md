# host

Host binary for the DBCN project. This program is responsible for the host-side logic and communicates with the `server` program.

How to run (from workspace root):

```powershell
# Run the host binary
cargo run -p host --
```

Notes:
- This crate is a binary (application). It expects the `server` to be running if it needs to communicate.

Windows build notes
-------------------
On Windows the Rust toolchain (MSVC) requires the Visual C++ build tools to compile many crates. If you see errors about `link.exe` not found when running `cargo check` or `cargo build`, install the "Build Tools for Visual Studio" (choose the "Desktop development with C++" workload).

Alternative: use WSL2 (Ubuntu) or a Linux environment for local builds if you prefer not to install the MSVC toolchain.
