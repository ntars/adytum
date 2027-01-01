function x = gammaincinv(y, a, tol)
% GAMMAINCINV  Inverse regularized lower incomplete gamma: gammainc(x,a) = y.
if nargin < 3 || isempty(tol), tol = 1e-12; end
if y <= 0, x = 0; return; end
if y >= 1, x = Inf; return; end
lo = 0;
hi = 1;
for k = 1:200
    if gammainc(hi, a) >= y, break; end
    hi = hi * 2;
end
for k = 1:200
    mid = (lo + hi) / 2;
    v = gammainc(mid, a);
    if abs(v - y) < tol, x = mid; return; end
    if v < y
        lo = mid;
    else
        hi = mid;
    end
end
x = (lo + hi) / 2;
end
