% polyadd, polymul, polydiv (analytic).
ok1 = isequal(polyadd([1 2 3], [4 5 6]), [5 7 9]);
ok2 = isequal(polyadd([1 2 3], [4 5]), [1 6 8]);
ok3 = isequal(polyadd([1; 2; 3], 4), [1 2 7]);
ok4 = isequal(polyadd([0 0 1], [1]), [0 0 2]);

ok5 = isequal(polymul([1 1], [1 -1]), [1 0 -1]);
ok6 = isequal(polymul([1; 2], [3; 4]), [3 10 8]);
ok7 = isequal(polymul([1 1], [1 1]), [1 2 1]);
ok8 = isequal(polymul(polymul([1 1], [1 1]), [1 1]), [1 3 3 1]);

[q1, r1] = polydiv([1 3 3 1], [1 1]);
ok9 = isequal(q1, [1 2 1]) && isequal(r1, 0);
[q2, r2] = polydiv([1 2 3], [1 1]);
ok10 = isequal(q2, [1 1]) && isequal(r2, 2);
[q3, r3] = polydiv([1 2], [1 2 3]);
ok11 = isequal(q3, 0) && isequal(r3, [1 2]);
[q4, r4] = polydiv([0 0 1 0], [2 0]);
ok12 = abs(q4 - 0.5) < 1e-14 && isequal(r4, 0);
[q5, r5] = polydiv([0 0], [1 1]);
ok13 = isequal(q5, 0) && isequal(r5, 0);

b = [1 2 3 4 5];
a = [1 -1 2];
[q6, r6] = polydiv(b, a);
ok14 = max(abs(polyadd(polymul(a, q6), r6) - b)) < 1e-12;
ok15 = max(abs(conv(a, q6) + [zeros(1, numel(b) - numel(r6)) r6] - b)) < 1e-12;

ok16 = false;
try
  polyadd([1 2; 3 4], [1 2]);
catch
  ok16 = true;
end
ok17 = false;
try
  polydiv([1 2], [0 0]);
catch
  ok17 = true;
end
ok18 = false;
try
  polymul([], [1 2]);
catch
  ok18 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18]);
