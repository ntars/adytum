x = fminsearch(@(x) sum((x - [1 -2]).^2), [0 0]); result = round(x * 1e6) / 1e6;
