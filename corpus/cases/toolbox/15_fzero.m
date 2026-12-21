x = fzero(@(t) t.^2 - 2, [1 2]);
result = round(x * 1e6) / 1e6;
