f = @(a, x) a(1) * exp(-a(2) * x);
a = lsqcurvefit(f, [1 0.5], [0 0.5 1 1.5], 2 * exp(-1 * [0 0.5 1 1.5]));
v = lsqnonlin(@(q) [q(1) - 3, q(2) + 1], [0 0]);
m = fitgmdist([1 1; 1.2 0.9; 5 5; 5.1 4.9], 2);
result = [round(a(1) * 1e4) / 1e4, round(a(2) * 1e4) / 1e4, v(1), v(2), round(m.mu(1, 1) * 1e3) / 1e3, round(m.mu(2, 2) * 1e3) / 1e3];
