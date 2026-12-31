function H = invhilb(n)
% INVHILB  Exact inverse of the n x n Hilbert matrix.
H = zeros(n, n);
for i = 1:n
    for j = 1:n
        H(i, j) = (-1)^(i + j) * (i + j - 1) * nchoosek(n + i - 1, n - j) * ...
                  nchoosek(n + j - 1, n - i) * nchoosek(i + j - 2, i - 1)^2;
    end
end
end
