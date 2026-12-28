function c = uniquetol(a, tol)
% UNIQUETOL  Unique values within tolerance (sorted).
if nargin < 2
    tol = 1e-12;
end
c = [];
for i = 1:numel(a)
    if ~any(abs(c - a(i)) <= tol)
        c(end + 1) = a(i);
    end
end
c = sort(c);
end
