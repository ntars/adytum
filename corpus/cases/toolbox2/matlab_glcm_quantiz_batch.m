I = [0 1; 2 3];
G = graycomatrix(I, 'NumLevels', 4, 'GrayLimits', [0 3], 'Offset', [0 1]);
E = zeros(4, 4); E(1, 2) = 1; E(3, 4) = 1;
ok1 = all(size(G) == [4 4]) && all(all(G == E));
Gs = graycomatrix(I, 'NumLevels', 4, 'GrayLimits', [0 3], 'Offset', [0 1], 'Symmetric', true);
Es = E + E.';
ok2 = all(all(Gs == Es));
Gv = graycomatrix(I, 'NumLevels', 4, 'GrayLimits', [0 3], 'Offset', [1 0]);
Ev = zeros(4, 4); Ev(1, 3) = 1; Ev(2, 4) = 1;
ok3 = all(all(Gv == Ev));
G2 = graycomatrix(I, 'NumLevels', 4, 'GrayLimits', [0 3], 'Offset', [0 1; 1 0]);
ok4 = all(size(G2) == [4 4 2]) && all(all(G2(:, :, 1) == E)) && all(all(G2(:, :, 2) == Ev));
ok5 = all(size(graycomatrix(ones(2, 2))) == [8 8]);
[idx, q] = quantiz([1 4 6 8], [3 5 7], [0 2 4 6]);
ok6 = all(idx == [0 1 2 3]) && all(q == [0 2 4 6]);
[idx2, q2] = quantiz([3 5 7], [3 5 7], [0 2 4 6]);
ok7 = all(idx2 == [0 1 2]) && all(q2 == [0 2 4]);
idx3 = quantiz([-2; 9], [3 5 7], [0 2 4 6]);
ok8 = all(size(idx3) == [2 1]) && idx3(1) == 0 && idx3(2) == 3;
ok9 = quantiz(4, [3 5 7], [0 2 4 6]) == 1;
ok10 = false;
try
    quantiz([1 2], [3 5 7], [0 2]);
catch
    ok10 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10]);
