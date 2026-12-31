function x = gammaincinv(a, p, tol)
% GAMMAINCINV  Inverse regularized lower incomplete gamma function.
if nargin < 3 || isempty(tol), tol = 1e-12; end
if p <= 0, x = 0; return; end
if p >= 1, x = Inf; return; end
lo = 0;
hi = 1;
for k = 1:200
    if gammainc(hi, a) >= p, break; end
    hi = hi * 2;
end
for k = 1:200
    mid = (lo + hi) / 2;
    v = gammainc(mid, a);
    if abs(v - p) < tol, x = mid; return; end
    if v < p
        lo = mid;
    else
        hi = mid;
    end
end
x = (lo + hi) / 2;
end
