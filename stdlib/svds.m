function s = svds(A, k)
% SVDS  Largest k singular values (full SVD, truncated).
if nargin < 2
    k = 6;
end
S = svd(A);
n = min(k, numel(S));
if n < 1
    s = [];
else
    s = S(1:n);
end
end
