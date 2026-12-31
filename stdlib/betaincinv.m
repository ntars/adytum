function x = betaincinv(a, b, p, tol)
% BETAINCINV  Inverse regularized incomplete beta function.
if nargin < 4 || isempty(tol), tol = 1e-12; end
if p <= 0, x = 0; return; end
if p >= 1, x = 1; return; end
lo = 0; hi = 1;
for k = 1:200
    mid = (lo + hi) / 2;
    v = betainc(mid, a, b);
    if abs(v - p) < tol, x = mid; return; end
    if v < p
        lo = mid;
    else
        hi = mid;
    end
end
x = (lo + hi) / 2;
end
