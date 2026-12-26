x = fsolve(@(x) x.^2 - 2, 1); result = round(x * 1e6) / 1e6;
