# Telemetry and networking

Adytum collects **no telemetry** and makes **no network calls** at runtime.
The binary has no analytics, update check, crash reporter or license check.

- `adytum eval`, `run`, `repl`, `oracle`, `bench`, `mat`, `mlx`, `formats`
  work fully offline.
- `scripts/install.sh --from-release` downloads only when explicitly asked.
- The WASM package runs entirely in the browser sandbox without network I/O.
- `cargo deny` / `cargo test` may need network only for dependency downloads
  at build time; offline builds work with a warmed cargo cache.
