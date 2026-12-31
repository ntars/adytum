function W = wilkinson(n)
% WILKINSON  Wilkinson symmetric tridiagonal test matrix.
W = zeros(n, n);
for i = 1:n
    W(i, i) = abs(i - (n + 1) / 2);
    if i < n
        W(i, i + 1) = 1;
        W(i + 1, i) = 1;
    end
end
end
