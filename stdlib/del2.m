function L = del2(U)
% DEL2  Discrete 2-D Laplacian (4U - neighbours)/4, replicated edges.
[m, n] = size(U);
L = zeros(m, n);
for i = 1:m
    for j = 1:n
        up = U(max(1, i - 1), j);
        dn = U(min(m, i + 1), j);
        lf = U(i, max(1, j - 1));
        rt = U(i, min(n, j + 1));
        L(i, j) = (4 * U(i, j) - up - dn - lf - rt) / 4;
    end
end
end
