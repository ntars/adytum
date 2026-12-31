[c, l, e] = pcacov(diag([3 1]));
ok1 = max(abs(l.' - [3 1])) == 0 && max(abs(e.' - [75 25])) == 0;
ok2 = abs(abs(det(c)) - 1) < 1e-12;
[co, sc, la, ts, ex] = princomp([1 2; 3 4; 5 6]);
ok3 = size(co, 1) == 2 && size(sc, 1) == 3 && numel(la) == 2;
ok4 = abs(sum(ex) - 100) < 1e-9 && numel(ts) == 3;
result = double([ok1 ok2 ok3 ok4]);
