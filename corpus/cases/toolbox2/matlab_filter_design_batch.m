% Chebyshev Type II design, group delay, residuez, convmtx (analytic).
H = @(w, b, a) sum(b .* exp(-1i * w * (0:numel(b)-1))) ./ sum(a .* exp(-1i * w * (0:numel(a)-1)));

[b1, a1] = cheby2(1, 20, 0.5);
ok1 = abs(H(0, b1, a1) - 1) < 1e-12;
ok2 = abs(20 * log10(abs(H(pi * 0.5, b1, a1))) + 20) < 1e-9;
[b2, a2] = cheby2(2, 20, 0.5);
ok3 = abs(H(0, b2, a2) - 1) < 1e-12;
ok4 = abs(20 * log10(abs(H(pi * 0.5, b2, a2))) + 20) < 1e-9;
wz = 2 * atan(sqrt(2));
ok5 = abs(H(wz, b2, a2)) < 1e-10;
[b3, a3] = cheby2(3, 30, 0.3);
ok6 = abs(H(0, b3, a3) - 1) < 1e-12;
ok7 = abs(20 * log10(abs(H(pi * 0.3, b3, a3))) + 30) < 1e-9;
ok8 = max(abs(roots(a3))) < 1;

gd_delay = grpdelay([0 1], 1, 7);
ok9 = max(abs(gd_delay - 1)) < 1e-12;
gd_avg = grpdelay([1 1], 1, 11);
ok10 = max(abs(gd_avg - 0.5)) < 1e-6;
gd_iir = grpdelay(1, [1 -0.5], 5);
ok11 = abs(gd_iir(1) - 1) < 1e-12;
ok12 = abs(gd_iir(end) + 1/3) < 1e-12;
ok13 = abs(gd_iir(3) + 0.2) < 1e-12;

[r1, p1, k1] = residuez([1 0.5], [1 -0.5]);
ok14 = abs(r1 - 2) < 1e-12 && abs(p1 - 0.5) < 1e-12 && abs(k1 + 1) < 1e-12;
[r2, p2, k2] = residuez([1 2 3], [1 -3 2]);
xs = [0; 0.3; 0.7];
Ht = (1 + 2 * xs + 3 * xs.^2) ./ (1 - 3 * xs + 2 * xs.^2);
Hr = r2(1) ./ (1 - p2(1) * xs) + r2(2) ./ (1 - p2(2) * xs) + k2(1);
ok15 = max(abs(Ht - Hr)) < 1e-12;
[r3, p3, k3] = residuez([1], [1 -2 1]);
xs2 = [0; 0.25; 0.4];
Ht2 = 1 ./ (1 - 2 * xs2 + xs2.^2);
Hr2 = r3(1) ./ (1 - p3(1) * xs2) + r3(2) ./ (1 - p3(2) * xs2).^2;
ok16 = max(abs(Ht2 - Hr2)) < 1e-12;
[r4, p4, k4] = residuez([2 1], [2 -1]);
ok17 = abs(r4 - 2) < 1e-12 && abs(p4 - 0.5) < 1e-12 && abs(k4 + 1) < 1e-12;

c = [1; 2; 3];
x = [4; 5];
ok18 = isequal((convmtx(c, 2) * x).', conv(c, x));
ok19 = isequal([4 5] * convmtx([1 2 3], 2), conv([1 2 3], [4 5]));
ok20 = isequal(size(convmtx(c, 2)), [4 2]) && isequal(size(convmtx([1 2 3], 2)), [2 4]);
ok21 = isequal(convmtx([1], 3), eye(3));
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21]);
