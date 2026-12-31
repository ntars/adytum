% tf2sos, sos2tf, zp2sos, sos2zp (analytic).
[s1, g1] = tf2sos([1 2 3], [1 -0.5 0.25]);
ok1 = isequal(size(s1), [1 6]) && max(abs(s1 - [1 2 3 1 -0.5 0.25])) < 1e-12 && abs(g1 - 1) < 1e-12;
[b1, a1] = sos2tf(s1, g1);
ok2 = max(abs(b1 - [1 2 3])) < 1e-12 && max(abs(a1 - [1 -0.5 0.25])) < 1e-12;
[s1b, g1b] = tf2sos([1], [1 -0.5 0.25]);
ok3 = max(abs(s1b - [1 0 0 1 -0.5 0.25])) < 1e-12 && abs(g1b - 1) < 1e-12;
[b1c, a1c] = sos2tf(s1b, g1b);
ok4 = max(abs(b1c - 1)) < 1e-12 && max(abs(a1c - [1 -0.5 0.25])) < 1e-12;

sos = [1 2 1 1 -0.5 0.25; 1 -1 0 1 0.3 0.1];
[b2, a2] = sos2tf(sos, 2);
ok5 = max(abs(b2 - [2 2 -2 -2])) < 1e-12;
ok6 = max(abs(a2 - [1 -0.2 0.2 0.025 0.025])) < 1e-12;
[b3, a3] = sos2tf(sos);
ok7 = max(abs(b3 - [1 1 -1 -1])) < 1e-12;
[sosr, gr] = tf2sos(b3, a3);
[br, ar] = sos2tf(sosr, gr);
ok8 = abs(gr - 1) < 1e-12 && max(abs(br - b3)) < 1e-8 && max(abs(ar - a3)) < 1e-8;

b4 = [1 2 3 4 5];
a4 = [1 -2.5 1.5 -0.2 0.04];
[sos4, g4] = tf2sos(b4, a4);
[bo, ao] = sos2tf(sos4, g4);
ok9 = max(abs(bo - b4)) < 1e-8 && max(abs(ao - a4)) < 1e-8;
[z4, p4, k4] = sos2zp(sos4, g4);
[sos4b, g4b] = zp2sos(z4, p4, k4);
[b4b, a4b] = sos2tf(sos4b, g4b);
ok10 = max(abs(b4b - b4)) < 1e-8 && max(abs(a4b - a4)) < 1e-8;

[z5, p5, k5] = sos2zp([1 2 1 1 -0.5 0.25], 2);
ok11 = max(abs(poly(z5) - [1 2 1])) < 1e-12 && max(abs(poly(p5) - [1 -0.5 0.25])) < 1e-12 && abs(k5 - 2) < 1e-12;
[sos6, g6] = zp2sos([-1; -1], [0.5 + 0.5i; 0.5 - 0.5i], 2);
ok12 = max(abs(sos6 - [1 2 1 1 -1 0.5])) < 1e-12 && abs(g6 - 2) < 1e-12;
[b6, a6] = sos2tf(sos6, g6);
ok13 = max(abs(b6 - [2 4 2])) < 1e-12 && max(abs(a6 - [1 -1 0.5])) < 1e-12;

[sos7, g7] = zp2sos([], 0.5, 1);
ok14 = max(abs(sos7 - [1 0 0 1 -0.5 0])) < 1e-12 && abs(g7 - 1) < 1e-12;
[b7, a7] = sos2tf(sos7, g7);
ok15 = max(abs(b7 - 1)) < 1e-12 && max(abs(a7 - [1 -0.5])) < 1e-12;

[sos8, g8] = tf2sos([0 1], [1 -0.5]);
[b8, a8] = sos2tf(sos8, g8);
ok16 = max(abs(b8 - [0 1])) < 1e-12 && max(abs(a8 - [1 -0.5])) < 1e-12 && abs(g8 - 1) < 1e-12;

[z9, p9, k9] = sos2zp([1 0 0 1 -0.5 0], 1);
[b9, a9] = zp2tf(z9, p9, k9);
b9t = b9;
while numel(b9t) > 1 && b9t(end) == 0
  b9t = b9t(1:end-1);
end
a9t = a9;
while numel(a9t) > 1 && a9t(end) == 0
  a9t = a9t(1:end-1);
end
ok17 = max(abs(b9t - 1)) < 1e-12 && max(abs(a9t - [1 -0.5])) < 1e-12 && abs(k9 - 1) < 1e-12;
ok18 = false;
try
  sos2tf([1 2 3 4 5]);
catch
  ok18 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18]);
