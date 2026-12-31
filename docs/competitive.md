# Competitive Monitoring (refresh every 4 weeks)

Status as of 2026-12 (refreshed 2026-12-23; Adytum no longer uses any external runtime or corpus). Sources: project
repositories, package registries and public documentation pages; no
numbers copied from vendors.

| Project | License | Status 2026-12 | Watch point |
|---|---|---|---|
| GNU Octave | GPLv3 | GPLv3 interpreter; not used by Adytum | observed as a competitor only — not a compatibility reference for acceptance |
| Scilab | CeCILL-2.1 | interpreter + Xcos; different language target | whether it moves toward `.m` compatibility (currently no) |
| RunMat | BSL 1.1 from 0.7.0 (Apache-2.0 after 3 years) | Cranelift JIT, GPU, large function count | compatibility depth, license change, Octave test-suite coverage |
| Beita Tianyuan (北太天元) | closed source commercial | plugins open-sourced; personal edition; university adoption | whether the core is ever opened, MIT plugin possibilities |
| OceanLab (海镜) | closed source commercial | MATLAB-style compatibility claim, sound-field/signal niche | whether it widens to a general runtime |
| MathWorks MATLAB | commercial | campus license restrictions history (2020-06) | licensing policy changes |

> **Review note (2026-12-30)**: the numbers below are automated gate counts
> (goldens, JIT consistency programs, existence checks). An independent
> black-box review the same day found behavior defects not covered by those
> gates (see `docs/acceptance.md` and `docs/usability.md`); treat this section
> as gate status, not as proof of usability.

## Our standing (2026-12-21)

- MIT + permissive-only dependency allowlist (`deny.toml`, cranelift
  Apache-2.0 WITH LLVM-exception, hdf5-pure MIT/Apache, zip MIT included) —
  the closed-source embeddable gap versus GPL/BSL alternatives is still open.
- Track T self-developed golden suites: 11 suites / 938 cases, 100% match
  against self-authored goldens (no external oracle).
- Cranelift JIT covers straight-line scalar bodies plus branches, while
  loops and `for` loops over scalar ranges (120 generated VM/JIT consistency
  programs + for-range consistency checks); array operations stay on the VM.
- Distribution surface: `.mat` v5/v6/v7.3, `.mlx`, C ABI (`libadytum`),
  WASM REPL bindings, stdlib `.m` toolbox.
