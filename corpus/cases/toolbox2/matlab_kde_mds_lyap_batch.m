% ksdensity, cmdscale, dlyap (analytic).
[f1, x1] = ksdensity([0; 0], [-1; 0; 1], 'Bandwidth', 1);
e1 = [exp(-0.5); 1; exp(-0.5)] / sqrt(2 * pi);
ok1 = max(abs(f1 - e1)) < 1e-12 && max(abs(x1 - [-1; 0; 1])) < 1e-12;
[f2, x2] = ksdensity([-1 0 1], 0, 'Bandwidth', 0.5);
ok2 = abs(f2 - (1 + 2 * exp(-2)) / (1.5 * sqrt(2 * pi))) < 1e-12;
[fr, xr] = ksdensity([-1 0 1], [-2 0 2], 'Bandwidth', 0.5);
ok3 = isequal(size(fr), [1 3]) && isequal(size(xr), [1 3]) && abs(fr(1) - fr(3)) < 1e-12;
[fk, xk] = ksdensity([-1 0 1], 0, 'Bandwidth', 0.5, 'Kernel', 'normal', 'Function', 'pdf');
ok4 = abs(fk - f2) < 1e-12;
[fd, xd] = ksdensity([0; 1; 2]);
h = (4 / 9)^(1 / 5);
q = 2;
refd = (exp(-0.5 * ((q - 0) / h)^2) + exp(-0.5 * ((q - 1) / h)^2) + 1) / (3 * h * sqrt(2 * pi));
ok5 = isequal(size(fd), [100 1]) && isequal(size(xd), [100 1]) && xd(1) == 0 && xd(end) == 2;
ok6 = abs(fd(end) - refd) < 1e-12;
xiw = linspace(-8, 8, 1601)';
[fw, xw] = ksdensity([-1; 0; 1], xiw, 'Bandwidth', 0.5);
ok7 = abs(trapz(xiw, fw) - 1) < 1e-3;

D4 = [0 1 2 3; 1 0 1 2; 2 1 0 1; 3 2 1 0];
[Y4, e4] = cmdscale(D4);
ok8 = max(abs(e4 - [5; 0; 0; 0])) < 1e-9;
ok9 = isequal(size(Y4), [4 1]) && max(abs(mean(Y4))) < 1e-9 && abs(norm(Y4) - sqrt(5)) < 1e-9;
ok10 = max(max(abs(pdist2(Y4, Y4) - D4))) < 1e-9;
ok11 = max(abs(sort(abs(Y4)) - [0.5; 0.5; 1.5; 1.5])) < 1e-9;

D2 = [0 1 1 sqrt(2); 1 0 sqrt(2) 1; 1 sqrt(2) 0 1; sqrt(2) 1 1 0];
[Y2, e2] = cmdscale(D2);
ok12 = max(abs(e2 - [1; 1; 0; 0])) < 1e-9;
ok13 = isequal(size(Y2), [4 2]) && max(max(abs(pdist2(Y2, Y2) - D2))) < 1e-9;
ok14 = max(max(abs(Y2' * Y2 - diag([1 1])))) < 1e-9 && max(abs(mean(Y2))) < 1e-9;

ok15 = abs(dlyap(0.5, 1) - 4/3) < 1e-12 && abs(dlyap(0.2, 2) - 25/12) < 1e-12;
Xd = dlyap(diag([0.5 0.2]), diag([1 2]));
ok16 = max(max(abs(Xd - diag([4/3 25/12])))) < 1e-12;
A = [0.4 0.2; 0 0.5];
Q = [2 1; 1 3];
X = dlyap(A, Q);
ok17 = max(max(abs(A * X * A' - X + Q))) < 1e-12 && max(max(abs(X - X'))) < 1e-12;
ok18 = abs(dlyap(0.5, 0.2, 1) - 10/9) < 1e-12;
A2 = [0.5 0.1; 0 0.4];
B2 = [0.3 0; 0.2 0.2];
C2 = [1 0.5; 0.5 2];
X3 = dlyap(A2, B2, C2);
ok19 = max(max(abs(A2 * X3 * B2' - X3 + C2))) < 1e-12;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19]);
