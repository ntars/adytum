# Competitive Monitoring (refresh every 4 weeks)

Status as of 2026-12 (refreshed 2026-12-21). Sources: project
repositories, package registries and public documentation pages; no
numbers copied from vendors.

| Project | License | Status 2026-12 | Watch point |
|---|---|---|---|
| GNU Octave | GPLv3 | 11.3.0 installed locally as Track T oracle; interpreter, no JIT/GPU | version and test-suite drift (locked in `corpus/oracle.json`) |
| Scilab | CeCILL-2.1 | interpreter + Xcos; different language target | whether it moves toward `.m` compatibility (currently no) |
| RunMat | BSL 1.1 from 0.7.0 (Apache-2.0 after 3 years) | Cranelift JIT, GPU, large function count | compatibility depth, license change, Octave test-suite coverage |
| Beita Tianyuan (北太天元) | closed source commercial | plugins open-sourced; personal edition; university adoption | whether the core is ever opened, MIT plugin possibilities |
| OceanLab (海镜) | closed source commercial | MATLAB-compatible, sound-field/signal niche | whether it widens to a general runtime |
| MathWorks MATLAB | commercial | campus license restrictions history (2020-06) | licensing policy changes |

## Our standing (2026-12-21)

- MIT + permissive-only dependency allowlist (`deny.toml`, cranelift
  Apache-2.0 WITH LLVM-exception, hdf5-pure MIT/Apache, zip MIT included) —
  the closed-source embeddable gap versus GPL/BSL alternatives is still open.
- Track T differential scores against GNU Octave 11.3.0: core 89/89,
  builtins 72/72, linalg 41/41, program 6/6, sparse 12/12, lang 29/29,
  toolbox 18/18, io 13/13 (100% across eight suites).
- Cranelift JIT covers straight-line scalar bodies plus branches and while
  loops (120 generated VM/JIT consistency programs); for-range loops and
  arrays stay on the VM.
- Distribution surface: `.mat` v5/v6/v7.3, `.mlx`, C ABI (`libadytum`),
  WASM REPL bindings, stdlib `.m` toolbox.
