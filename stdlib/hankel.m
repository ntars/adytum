function H = hankel(c)
% HANKEL  Hankel matrix whose first column is c.
n = numel(c);
H = zeros(n, n);
for i = 1:n
    for j = 1:n
        k = i + j - 1;
        if k <= n
            H(i, j) = c(k);
        end
    end
end
end
