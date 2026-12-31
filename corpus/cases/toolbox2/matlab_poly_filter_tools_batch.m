% residue, unmkpp, sgolay, convn (analytic).
[r1, p1, k1] = residue([1 2], [1 3 2]);
sv = [0.5; 2; 3.5];
H = (sv + 2) ./ (sv.^2 + 3 * sv + 2);
Hr = zeros(3, 1);
for i = 1:2
  Hr = Hr + r1(i) ./ (sv - p1(i));
end
ok1 = max(abs(H - Hr)) < 1e-12 && isempty(k1) && max(abs(sort(p1) - [-2; -1])) < 1e-12;

[r2, p2, k2] = residue([1 0 1], [1 0 0]);
H2 = (sv.^2 + 1) ./ sv.^2;
Hr2 = polyval(k2, sv) + r2(1) ./ sv + r2(2) ./ sv.^2;
ok2 = max(abs(H2 - Hr2)) < 1e-12 && abs(k2 - 1) < 1e-12;

[r3, p3, k3] = residue([1], [1 2 1]);
H3 = 1 ./ (sv + 1).^2;
Hr3 = r3(1) ./ (sv + 1) + r3(2) ./ (sv + 1).^2;
ok3 = max(abs(H3 - Hr3)) < 1e-12 && isempty(k3);

[r4, p4, k4] = residue([2 3], [4 2]);
ok4 = abs(r4 - 0.5) < 1e-12 && abs(p4 + 0.5) < 1e-12 && abs(k4 - 0.5) < 1e-12;

[r5, p5, k5] = residue([1 2 3 4], [1 1]);
ok5 = abs(r5 - 2) < 1e-12 && abs(p5 + 1) < 1e-12 && max(abs(k5 - [1 1 2])) < 1e-12;

pp = mkpp([0 1 2], [1 0 0; 2 0 0]);
[br, cf, np, ord, dm] = unmkpp(pp);
ok6 = isequal(br, [0 1 2]) && isequal(cf, [1 0 0; 2 0 0]);
ok7 = np == 2 && ord == 3 && dm == 1;
pp2 = mkpp(br, cf);
xq = [0 0.5 1.25 2];
ok8 = max(abs(ppval(pp, xq) - ppval(pp2, xq))) < 1e-12;

b = sgolay(2, 5);
c = [-3 12 17 12 -3] / 35;
r1row = [31 9 -3 -5 3] / 35;
ok9 = max(abs(b(3, :) - c)) < 1e-12 && max(abs(b(1, :) - r1row)) < 1e-12;
ok10 = max(max(abs(b - b'))) < 1e-12;
x5 = [9; 2; 1; 6; 17];
ok11 = max(abs(b * x5 - x5)) < 1e-12;
bw = sgolay(2, 5, [1 2 3 2 1]);
ok12 = max(abs(bw * x5 - x5)) < 1e-12 && max(abs(bw * ones(5, 1) - ones(5, 1))) < 1e-12;
[b2, g2] = sgolay(2, 5);
t = [-2; -1; 0; 1; 2];
V = [ones(5, 1), t, t.^2];
ok13 = isequal(size(g2), [5 3]) && max(max(abs(b2 - g2 * V'))) < 1e-12;
bs = sgolay(1, 7);
ok14 = max(abs(bs(4, :) - 1/7)) < 1e-12;

ok15 = isequal(convn([1 2], [1 1]), [1 3 2]);
ok16 = isequal(convn([1; 2], [1; 1]), [1; 3; 2]);
ok17 = isequal(convn([1 2 3], [1 1], 'valid'), [3 5]);
A2 = [1 2; 3 4];
B2 = [1 0; 0 1];
ok18 = isequal(convn(A2, B2, 'same'), conv2(A2, B2, 'same')) && isequal(convn(A2, B2), conv2(A2, B2));
A3 = reshape(1:8, [2 2 2]);
B3 = reshape([1 1], [1 1 2]);
C3 = convn(A3, B3);
A1 = A3(:, :, 1);
A2s = A3(:, :, 2);
ok19 = isequal(size(C3), [2 2 3]) && isequal(C3(:, :, 1), A1) && isequal(C3(:, :, 3), A2s);
ok20 = max(max(abs(C3(:, :, 2) - (A1 + A2s)))) < 1e-12;
ok21 = max(max(abs(convn(A3, B3, 'valid') - (A1 + A2s)))) < 1e-12;
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21]);
