# Security Policy

## Supported versions

The current supported line is **1.0.x** (initial LTS line, see `docs/lts.md`).
Security fixes are applied to the latest patch of each supported line.

## Reporting a vulnerability

Please do not open a public issue for security problems. Use GitHub's private
vulnerability reporting (Security → Report a vulnerability) on the repository.
Include:

- the affected version (`adytum --version`) and platform;
- a minimal `.m` input or command line that reproduces the problem;
- the observed behaviour and its potential impact.

We aim to acknowledge reports within 7 days.

## Scope notes

Adytum executes local `.m` files and never opens network connections. The
parser and VM treat input as untrusted: panics, unbounded memory growth or
stack exhaustion triggered by malformed input are in scope. `adytum repl` and
`run` execute local code by design; executing a script the user chose is not a
vulnerability.
