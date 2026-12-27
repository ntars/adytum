d = datetime({'2026-03-01','2026-01-15','2026-02-10'});
t = sort(d, 'descend');
result = [t(1).Month, t(2).Month, t(3).Month];
