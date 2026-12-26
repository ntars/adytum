x = fminunc(@(x) sum((x - [2 -1]).^2), [0 0]); result = round(x * 1e6) / 1e6;
