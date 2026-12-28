# Embedding Adytum

## C ABI (`include/adytum.h`, `libadytum`)

Build: `cargo build --release -p adytum-capi` → `target/release/libadytum.{dylib,so,a}`
(`ADYTUM_ABI_VERSION = 2`).

| Function | Purpose |
|---|---|
| `adytum_session_new()` / `adytum_session_free(s)` | create / destroy a session |
| `adytum_session_eval(s, code, &out)` | evaluate code; returns 0 ok / 1 runtime error; `*out` is console text |
| `adytum_session_eval_error(s, code)` | evaluate and return only the error text (empty if ok) |
| `adytum_session_get(s, name)` | variable value as packed text (row-major CSV, arrays space-separated) |
| `adytum_session_set(s, name, code)` | evaluate code and bind its first result to `name` |
| `adytum_session_delete(s, name)` | remove a variable |
| `adytum_session_list(s)` | newline-separated sorted variable names |
| `adytum_session_clear(s)` | clear the workspace |
| `adytum_session_run_file(s, path)` | run a `.m` file in the session |
| `adytum_session_workspace_len(s)` | number of variables |
| `adytum_version()` | version string (static, do not free) |
| `adytum_abi_version()` | ABI version number |
| `adytum_string_free(text)` | free every `char*` returned by the API |

**Memory**: every `char*` returned by the API (eval output, get, list,
eval_error) must be released with `adytum_string_free`. `adytum_version()`
returns a static string and must not be freed.

**Threads**: a session is not synchronized; use one session per thread.

## Rust

See `examples/embed/rust/embed.rs` (direct `extern "C"` declarations against
`libadytum`, compiled with `rustc --edition 2021 ... -L target/release -l adytum`).

## Python

See `examples/embed/python/embed.py` (ctypes; pass the path to
`libadytum.dylib`/`.so`). Returned `c_void_p` values are freed with
`adytum_string_free`.

## WASM

`scripts/build_wasm.sh` builds `adytum_wasm` (`WasmRepl.eval(code)` /
`workspace_size()`); `examples/wasm/index.html` is a browser REPL example.
The wasm package is pure computation without network access.

## Examples

```sh
bash examples/embed/run_all.sh
# c: eval rc=0 out=42
# python: eval rc=0 out=42
# rust: eval rc=0 out=42
# embed examples: ok
```

## Calling C libraries from .m (`calllib`)

`adytum-ffi` wraps `libloading`: `loadlibrary(name)`, `calllib(name, func,
args...)` (0–4 f64 args, f64 result), `libisloaded(name)`,
`unloadlibrary(name)`. On macOS `'libm'` resolves to `/usr/lib/libSystem.B.dylib`.

```matlab
loadlibrary('libm')
y = calllib('libm', 'cos', 0)        % 1
z = calllib('libm', 'pow', 2, 10)    % 1024
```
