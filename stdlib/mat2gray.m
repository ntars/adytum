function J = mat2gray(A, lim)
% MAT2GRAY  Normalize matrix to [0,1] (optionally with explicit limits).
if nargin < 2 || isempty(lim)
    lo = min(A(:)); hi = max(A(:));
else
    lo = lim(1); hi = lim(2);
end
if hi == lo
    J = zeros(size(A));
else
    J = (double(A) - lo) / (hi - lo);
    J(J < 0) = 0;
    J(J > 1) = 1;
end
end
