v = [3 NaN 1 NaN 2];
[s, i] = sort(v);
result = [s(1:4), isnan(s(5))];
