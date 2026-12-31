ok1 = abs(subspace([1; 0], [0; 1]) - pi/2) < 1e-12 && abs(subspace([1; 0], [1; 0])) < 1e-12;
ok2 = abs(normest([3 4]) - 5) < 1e-12;
d = eigs([2 0; 0 -3], 1);
ok3 = abs(d - (-3)) < 1e-12;
C = xcorr2([1 2], [1 1]);
ok4 = size(C, 1) == 1 && size(C, 2) == 3 && abs(C(2) - 3) < 1e-12;
result = double([ok1 ok2 ok3 ok4]);
