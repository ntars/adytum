# Reproducible build check

- rustc: rustc 1.100.1 (20ddd0171 2026-11-25)
- first build sha256:  `d7fd57d2b0b211f3927e794d5507dede425ba7e6c80f3d52bc2ae53881f76e2a`
- second build sha256: `d7fd57d2b0b211f3927e794d5507dede425ba7e6c80f3d52bc2ae53881f76e2a`
- result: **identical**

Check: `bash scripts/reproducible.sh` rebuilds `adytum` twice from the same
`--locked` inputs and compares the binary hashes.
