# Quick start (10 minutes)

1. Install: `scripts/install.sh --from-release --version 1.0.0 --prefix ~/.local`
2. First run: `adytum eval "disp(2+3)"` → 5
3. Script: write `a.m` (`x = 1:5; disp(sum(x))`) then `adytum a.m`
4. Help: `adytum eval "help plot"`
5. Plot: `adytum eval "figure; plot(1:5); saveas('out.svg')"`
6. CSV: `adytum eval "disp(readmatrix('data.csv'))"`
7. Tables: `adytum eval "T = table([1;2], 'VariableNames', {'A'}); disp(height(T))"`
8. Errors: run a bad script and read `file:line:col: code: message`
9. Offline: offline bundles no network, no telemetry (`docs/telemetry.md`)
10. Learn more: `docs/manual/` chapters 00–06, `docs/api-reference.md`
