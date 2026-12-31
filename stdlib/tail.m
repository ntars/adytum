function R = tail(A, k)
% TAIL  Last k rows of a table/array (default 8).
if nargin < 2 || isempty(k), k = 8; end
if istable(A)
    n = height(A);
    if n == 0
        R = A;
    else
        R = A(max(1, n - k + 1):n, :);
    end
else
    if isvector(A)
        n = numel(A);
        R = A(max(1, n - k + 1):n);
    else
        n = size(A, 1);
        R = A(max(1, n - k + 1):n, :);
    end
end
end
