a = integral2(@(x,y) x.^2 + y.^2, 0, 1, 0, 1);
b = integral2(@(x,y) exp(x.*y), 0, 1, 0, 1);
result = [round(a * 1e9) / 1e9, round(b * 1e9) / 1e9];
