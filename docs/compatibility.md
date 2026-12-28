# Compatibility promise (1.x)

Adytum 1.x promises stability for the following surfaces. Behaviour is
checked by the self-developed Track T corpus (`docs/testing.md`) and
`docs/compat.md` is the single source of truth for tested semantics.

| Surface | Stability | Verification |
|---|---|---|
| `.m` language core | stable in 1.x | `oracle run --suite core/lang/program` |
| Builtin functions | additive only | `oracle run --suite builtins/toolbox` |
| CLI subcommands & JSON schemas (`adytum.*/v1`) | stable | `adytum oracle run --json`, `bench --json` |
| C ABI | stable (`ADYTUM_ABI_VERSION = 2`) | `make capi-smoke` |
| WASM bindings (`WasmRepl`) | stable | `scripts/wasm_smoke.sh` |
| Data formats | `.mat` v5/v6/v7.3, `.mlx`, `.fig`, `.slx`, `.p` (identify) | `oracle run --suite formats` |
| File format writing | `.mat` v5/v6/v7.3, `.mlx`, `.xlsx` (single sheet) | `oracle run --suite io` |

Breaking changes are listed in `CHANGELOG.md` with a `BREAKING` marker and
require a major version bump (`docs/versioning.md`). Known deliberate
differences are tracked in `docs/compat.md`.
