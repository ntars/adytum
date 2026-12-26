x = fminsearch(@(x) sum((x - 3).^2), [0]); result = round(x * 1e6) / 1e6;
