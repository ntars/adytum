function Y = squareform(X)
% SQUAREFORM  Convert pdist vector to symmetric matrix (and back).
if isvector(X)
    y = X(:);
    n = numel(y);
    m = round((1 + sqrt(1 + 8 * n)) / 2);
    Y = zeros(m, m);
    k = 1;
    for j = 2:m
        for i = 1:j-1
            Y(i, j) = y(k);
            Y(j, i) = y(k);
            k = k + 1;
        end
    end
else
    m = size(X, 1);
    y = [];
    for j = 2:m
        for i = 1:j-1
            y(end + 1) = X(i, j);
        end
    end
    Y = y;
end
end
