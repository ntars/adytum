function P = pascal(n)
% PASCAL  Symmetric Pascal matrix (binomial coefficients).
P = zeros(n, n);
for i = 1:n
    for j = 1:n
        P(i, j) = nchoosek(i + j - 2, i - 1);
    end
end
end
