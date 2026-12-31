function D = pdist(X, metric)
% PDIST  Pairwise distances between rows of X.
if nargin < 2, metric = 'euclidean'; end
[n, p] = size(X);
out = [];
for i = 1:n-1
    for j = i+1:n
        d = 0;
        if strcmpi(metric, 'cityblock')
            for c = 1:p
                d = d + abs(X(i, c) - X(j, c));
            end
        elseif strcmpi(metric, 'chebyshev')
            d = max(abs(X(i, :) - X(j, :)));
        elseif strcmpi(metric, 'cosine')
            d = 1 - (X(i, :) * X(j, :)') / (norm(X(i, :)) * norm(X(j, :)));
        else
            for c = 1:p
                d = d + (X(i, c) - X(j, c))^2;
            end
            d = sqrt(d);
        end
        out(end + 1) = d;
    end
end
D = out;
end
