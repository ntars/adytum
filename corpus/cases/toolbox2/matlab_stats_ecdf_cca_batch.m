% ecdf, canoncorr, linkage, cluster (analytic).
[f1, x1] = ecdf([3 1 2]);
ok1 = isequal(x1, [1; 2; 3]) && max(abs(f1 - [1/3; 2/3; 1])) < 1e-12;
[f2, x2] = ecdf([1 2 2 3]);
ok2 = isequal(x2, [1; 2; 3]) && max(abs(f2 - [1/4; 3/4; 1])) < 1e-12;
h = ecdf([1 2 3]);
ok3 = abs(h(2) - 2/3) < 1e-12 && abs(h(2.5) - 2/3) < 1e-12;
ok4 = h(0) == 0 && h(3) == 1;

u1 = [1; -1; 0; 0] / sqrt(2);
u2 = [0; 0; 1; -1] / sqrt(2);
w = [1; 1; -1; -1] / 2;
X = [u1 u2];
Y = [u1, 0.6 * u2 + 0.8 * w];
[A, B, r, U, V] = canoncorr(X, Y);
ok5 = isequal(size(r), [1 2]) && max(abs(r - [1 0.6])) < 1e-12;
ok6 = max(max(abs(U' * U - eye(2)))) < 1e-12 && max(max(abs(V' * V - eye(2)))) < 1e-12;
ok7 = abs(U(:, 1)' * V(:, 1) - 1) < 1e-12 && abs(U(:, 2)' * V(:, 2) - 0.6) < 1e-12;
ok8 = abs(U(:, 1)' * V(:, 2)) < 1e-12 && abs(U(:, 2)' * V(:, 1)) < 1e-12;
ok9 = max(max(abs(X * A - U))) < 1e-12 && max(max(abs(Y * B - V))) < 1e-12;
T = [2 1; 0 3];
S = [1 2; 2 1];
[A2, B2, r2] = canoncorr(X * T, Y * S);
ok10 = max(abs(r2 - [1 0.6])) < 1e-12;
xr = [1; 2; 3; 4];
yr = 3 * xr + 1;
[Ar, Br, rr] = canoncorr(xr, yr);
ok11 = abs(rr - 1) < 1e-12;

X4 = [0 0; 1 0; 4 0; 5 0];
Zs = linkage(X4, 'single');
Zc = linkage(X4, 'complete');
Za = linkage(X4, 'average');
ok12 = max(max(abs(Zs - [1 2 1; 3 4 1; 5 6 3]))) < 1e-12;
ok13 = max(max(abs(Zc - [1 2 1; 3 4 1; 5 6 5]))) < 1e-12;
ok14 = max(max(abs(Za - [1 2 1; 3 4 1; 5 6 4]))) < 1e-12;
X3 = [0 0; 1 1; 4 0];
Zcb = linkage(X3, 'single', 'cityblock');
ok15 = max(max(abs(Zcb - [1 2 2; 3 4 4]))) < 1e-12;

ok16 = isequal(cluster(Zs, 'maxclust', 2), [1; 1; 2; 2]);
ok17 = isequal(cluster(Zs, 'cutoff', 2), [1; 1; 2; 2]);
ok18 = isequal(cluster(Zs, 'maxclust', 3), [1; 1; 2; 3]);
ok19 = isequal(cluster(Zs, 'cutoff', 0.5), [1; 2; 3; 4]);
ok20 = isequal(cluster(Zs, 'maxclust', 1), [1; 1; 1; 1]);
ok21 = isequal(cluster(Zs, 'cutoff', 3, 'criterion', 'distance'), [1; 1; 1; 1]);
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21]);
