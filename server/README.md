# server

Server binary for the DBCN project. This program is responsible for server-side logic and communicates with the `host` program.

How to run (from workspace root):

```powershell
# Run the server binary
cargo run -p server --
```

Notes:
- This crate is a binary (application). Start the server prior to running the host if the host depends on it.
