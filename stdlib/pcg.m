function [x, flag, relres, iter] = pcg(A, b, tol, maxit)
% PCG  Preconditioned conjugate gradient (no preconditioner) for SPD systems.
if nargin < 3 || isempty(tol), tol = 1e-6; end
b = b(:);
n = numel(b);
if nargin < 4 || isempty(maxit), maxit = min(1000, n * 10); end
x = zeros(n, 1);
r = b - A * x;
p = r;
rsold = r' * r;
bnorm = norm(b);
flag = 0;
iter = 0;
for k = 1:maxit
    iter = k;
    Ap = A * p;
    denom = p' * Ap;
    if denom == 0
        break;
    end
    alpha = rsold / denom;
    x = x + alpha * p;
    r = r - alpha * Ap;
    rsnew = r' * r;
    if sqrt(rsnew) <= tol * max(bnorm, 1)
        break;
    end
    p = r + (rsnew / rsold) * p;
    rsold = rsnew;
end
relres = norm(b - A * x) / max(bnorm, 1);
end
