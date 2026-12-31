% waverec/appcoef/wrcoef/plomb (analytic).
x = 1:8;
[c, l] = wavedec(x, 2);
ok1 = isequal(l, [2 2 4]) && max(abs(waverec(c, l) - x)) < 1e-12;
[c3, l3] = wavedec(x, 3);
ok2 = isequal(l3, [1 1 2 4]) && max(abs(waverec(c3, l3) - x)) < 1e-12;
cm = [(1 + 2) / sqrt(2), (3 + 4) / sqrt(2), (1 - 2) / sqrt(2), (3 - 4) / sqrt(2)];
ok3 = max(abs(waverec(cm, [2 2]) - [1 2 3 4])) < 1e-12;
[c1, l1] = wavedec([1 2 3 4], 1);
ok4 = max(abs(c1 - cm)) < 1e-12 && isequal(l1, [2 2]);

a2 = appcoef(c, l, 'haar', 2);
ok5 = max(abs(a2 - [5 13])) < 1e-12;
a1 = appcoef(c, l, 'haar', 1);
ok6 = max(abs(a1 - [3 7 11 15] / sqrt(2))) < 1e-12;
a0 = appcoef(c, l, 'haar', 0);
ok7 = max(abs(a0 - x)) < 1e-12;
ok8 = max(abs(appcoef(c, l, 'haar') - a2)) < 1e-12 && max(abs(appcoef(c, l, 1) - a1)) < 1e-12;

ya = wrcoef('a', c, l, 'haar', 2);
ok9 = max(abs(ya - [2.5 2.5 2.5 2.5 6.5 6.5 6.5 6.5])) < 1e-12;
yd1 = wrcoef('d', c, l, 'haar', 1);
ok10 = max(abs(yd1 - [-0.5 0.5 -0.5 0.5 -0.5 0.5 -0.5 0.5])) < 1e-12;
yd2 = wrcoef('d', c, l, 'haar', 2);
ok11 = max(abs(yd2 - [-1 -1 1 1 -1 -1 1 1])) < 1e-12;
ok12 = max(abs(ya + yd2 + yd1 - x)) < 1e-12;
ok13 = max(abs(wrcoef('a', c, l, 'haar', 0) - x)) < 1e-12 && max(abs(wrcoef('d', c, l, 1) - yd1)) < 1e-12;

ok14 = false;
try
  waverec(c, [2 2 3]);
catch
  ok14 = true;
end
ok15 = false;
try
  appcoef(c, l, 'haar', 5);
catch
  ok15 = true;
end
ok16 = false;
try
  appcoef(c, [2 2 3], 'haar', 1);
catch
  ok16 = true;
end
ok17 = false;
try
  wrcoef('x', c, l, 'haar', 1);
catch
  ok17 = true;
end
ok18 = false;
try
  wrcoef('d', c, l, 'haar', 0);
catch
  ok18 = true;
end
ok19 = false;
try
  wrcoef('a', c, [2 2 3], 'haar', 1);
catch
  ok19 = true;
end

N = 8;
tt = 0:N - 1;
xx = cos(2 * pi * tt / N);
[p1, f1] = plomb(xx);
ok20 = isequal(f1, [0 0.125 0.25 0.375 0.5]) && p1(1) == 0;
ok21 = abs(p1(2) - 4) < 1e-10 && max(p1(3:5)) < 1e-12;
p2 = plomb(xx, 1, [1 / N 2 / N]);
ok22 = abs(p2(1) - 4) < 1e-10 && abs(p2(2)) < 1e-12;
p3 = plomb(2 * xx, 1, [1 / N]);
ok23 = abs(p3 - 16) < 1e-10;
p4 = plomb(5 * ones(1, N), 1, [0 1 / N]);
ok24 = max(abs(p4)) == 0;
[p5, f5] = plomb(xx, 2);
ok25 = isequal(f5, [0 0.25 0.5 0.75 1]) && abs(p5(2) - 2) < 1e-10;
p6 = plomb(xx, 0:N - 1, [1 / N]);
ok26 = abs(p6 - 4) < 1e-10;
tn = [0 0.1 0.22 0.35 0.48 0.6 0.74 0.86 0.95];
xn = cos(2 * pi * 2 * tn);
fg = 0:0.02:4;
pg = plomb(xn, tn, fg);
[mx, im] = max(pg);
ok27 = abs(fg(im) - 2) < 0.1 && mx > 0.5 && all(pg >= 0) && isequal(size(pg), size(fg));
pg2 = plomb(3 * xn, tn, fg);
ok28 = max(abs(pg2 - 9 * pg)) < 1e-10;
pcol = plomb(xx, 1, [1 / N; 2 / N]);
ok29 = isequal(size(pcol), [2 1]) && abs(pcol(1) - 4) < 1e-10;
ok30 = false;
try
  plomb(xx, [0:N - 2], [0.1]);
catch
  ok30 = true;
end
ok31 = false;
try
  plomb(xx, 1, [-0.1 0.1]);
catch
  ok31 = true;
end
ok32 = false;
try
  plomb(ones(2, 2), 1, [0.1]);
catch
  ok32 = true;
end
ok33 = false;
try
  plomb(ones(1, 1), 1, [0.1]);
catch
  ok33 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33]);
