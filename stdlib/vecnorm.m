function y = vecnorm(A, p, dim)
% VECNORM  Vector-wise norm along a dimension (default p=2, dim=1).
if nargin < 2 || isempty(p), p = 2; end
if nargin < 3 || isempty(dim)
    if isvector(A) && size(A, 1) == 1
        dim = 2;
    else
        dim = 1;
    end
end
if isinf(p)
    y = max(abs(A), [], dim);
else
    y = sum(abs(A).^p, dim).^(1 ./ p);
end
end
