P = periodogram([1 2 3 4]);
W = pwelch([1 2 3 4]);
y = resample([1 2 3 4], 2, 1);
[idx, C] = kmeans([1 1; 1.1 1; 5 5; 5.1 5], 2);
C2 = normxcorr2([1 0], [1 0 1]);
result = [size(P, 1), size(P, 2), size(W, 2), size(y, 2), idx(1), idx(3), C(1, 1), C(2, 1), size(C2, 1)];
