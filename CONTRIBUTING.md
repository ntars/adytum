# Contributing to Adytum

Thanks for helping build a clean-room, MIT-licensed `.m` runtime.

## Ground rules

1. **License hygiene.** Every line you contribute is offered under MIT. Do not
   copy code, tests, or documentation text from GNU Octave (GPLv3), Scilab
   (CeCILL-2.1), RunMat (BSL 1.1) or MathWorks documentation. Octave is only
   ever run as an external oracle on your machine; its files never enter the
   repository.
2. **Semantics need evidence.** Behaviour changes must come with a Track T
   case (or a syntax corpus case) and an entry in `docs/compat.md` recording
   whether Adytum matches MATLAB/Octave or deliberately differs.
3. **Dependencies need permission.** New dependencies must be on the allowlist
   in `deny.toml` (MIT / Apache-2.0 / Apache-2.0 WITH LLVM-exception / BSD /
   ISC / Unicode / Zlib) and listed in `THIRD-PARTY.md`.
4. **Versioning.** Workspace version starts at `1.0.0`; prerelease suffixes
   (`-alpha.N`, `-beta.N`, `-rc.N`) are allowed for testing and must not
   survive into a release artifact. Never use a `v` prefix.

## Workflow

```sh
make fmt      # rustfmt
make lint     # clippy -D warnings
make test     # workspace tests
make deny     # license + advisory gate
make ci       # all of the above, plus bench smoke
```

Before opening a pull request:

- `make ci` passes;
- new public items have doc comments (`missing_docs` is warn; clippy denies
  warnings in CI);
- new corpus cases are registered in `corpus/manifest.json`;
- `CHANGELOG.md` has a line under `[Unreleased]` when user-visible behaviour
  changes.

## Commit messages

Short imperative summary, optional body explaining the "why". One topic per
commit.
