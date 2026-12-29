x = [0 1 2 3];
y = [0 1 4 9];
a = interp1(x, y, 1.5);
b = spline(x, y, 1.5);
c = pchip(x, y, 1.5);
result = [a, round(b * 1000) / 1000, round(c * 1000) / 1000];
