function R = head(A, k)
% HEAD  First k rows of a table/array (default 8).
if nargin < 2 || isempty(k), k = 8; end
if istable(A)
    n = min(k, height(A));
    R = A(1:n, :);
else
    if isvector(A)
        R = A(1:min(k, numel(A)));
    else
        R = A(1:min(k, size(A, 1)), :);
    end
end
end
