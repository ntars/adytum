d = datetime({'2026-03-01','2026-01-15','2026-02-10'});
s = sort(d);
result = [s(1).Month, s(2).Month, s(3).Month];
