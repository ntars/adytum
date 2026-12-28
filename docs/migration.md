# Migrating from MATLAB / Octave

## Checklist

- Run `python3 scripts/migrate_m.py <path>` to scan `.m` files for
  incompatibilities (function coverage, syntax constructs).
- Check `docs/compat.md` for deliberate differences; `docs/api-reference.md`
  for available functions; `docs/api-reference.md` for generated API lists.
- Verify results with self-authored golden tests (`adytum oracle run`).

## Common differences

- `load(file)`: Adytum always assigns variables (documented difference).
- `help` reads `.m` signatures and leading `%` comments.
- `datetime` is a struct with `Year/Month/Day/Hour/Minute/Second/TimeZone`.
- `.slx` / `.mlx` / `.fig` / `.p` are file-level inspected only.
- `#` comments are not accepted.

## Scripts

- `scripts/migrate_m.py` reports extension usage, `eval`/`feval`, `global`,
  `keyboard` and other constructs worth reviewing.
