A = [4 3; 6 3];
d = det(A);
iA = inv(A);
[q, r] = qr(A);
[u, s, v] = svd(A);
result = [d, round(iA(1, 1) * 1000) / 1000, size(r, 1), round(s(1, 1) * 1000) / 1000, size(u, 2)];
