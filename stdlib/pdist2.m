function D = pdist2(X, Y, metric)
% PDIST2  Pairwise distances between rows of X and rows of Y.
if nargin < 3, metric = 'euclidean'; end
m = size(X, 1);
n = size(Y, 1);
p = size(X, 2);
D = zeros(m, n);
for i = 1:m
    for j = 1:n
        d = 0;
        if strcmpi(metric, 'cityblock')
            for c = 1:p
                d = d + abs(X(i, c) - Y(j, c));
            end
        elseif strcmpi(metric, 'chebyshev')
            d = max(abs(X(i, :) - Y(j, :)));
        elseif strcmpi(metric, 'cosine')
            d = 1 - (X(i, :) * Y(j, :)') / (norm(X(i, :)) * norm(Y(j, :)));
        else
            for c = 1:p
                d = d + (X(i, c) - Y(j, c))^2;
            end
            d = sqrt(d);
        end
        D(i, j) = d;
    end
end
end
