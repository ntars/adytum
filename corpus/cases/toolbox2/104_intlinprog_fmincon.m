[xi, fi] = intlinprog([-1 -2], [1 2], [1 1], [3]);
f = @(v) (v(1) - 1)^2 + (v(2) - 2)^2;
[xf, ff] = fmincon(f, [0 0], [1 1], [2]);
result = [xi(1), xi(2), fi, round(xf(1) * 1e3) / 1e3, round(xf(2) * 1e3) / 1e3, round(ff * 1e3) / 1e3];
