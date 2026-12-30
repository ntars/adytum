# ADR 0020 — `duration` as a typed struct (not a new `Value` variant)

- Status: accepted (2026-12-30, RT-04a)
- Context: MATLAB `duration` / `calendarDuration` must behave as first-class
  types (`class`, arithmetic, computed properties, display) without adding a
  new `Value` variant and touching every builtin.
- Decision: follow the existing `datetime` pattern — a struct with a type
  predicate evaluated in the VM / builtins dispatch:
  - `duration` = scalar struct `{Seconds: double}`; `is_duration_struct`
    requires exactly one `Seconds` field holding a numeric scalar.
  - `calendarDuration` = scalar struct with `Months` and `Days`
    (`is_calendar_duration_struct`).
  - `datetime` keeps its `Year/Month/Day/Hour/Minute/Second` fields and its
    predicate explicitly excludes the two duration shapes.
- Consequences:
  - `class(days(10)) == "duration"`, `isa(x,"duration")` — via predicates in
    `adytum-core`, `class`, `isa`, display.
  - Computed properties (`Minutes`, `Hours`, `Days`, `Milliseconds`) are
    evaluated in the VM field read of a duration struct.
  - Arithmetic (`dur±dur`, `dur*scalar`, `scalar*dur`, `dur/scalar`,
    `dur/dur -> double`, unary minus, comparisons) is dispatched in the VM
    binary/unary operators before numeric coercion.
  - Display is custom (`<60s -> "N sec"`, `<3600 -> "N min"`,
    `<86400 -> "N hr"`, else `"N days"`, `NaN -> "NaN"`); recorded in
    `docs/compat.md`.
