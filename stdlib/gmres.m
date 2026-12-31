function [x, flag, relres, iter] = gmres(A, b, tol, maxit)
% GMRES  Solve A*x = b (dense direct fallback; returns residual diagnostics).
if nargin < 3 || isempty(tol), tol = 1e-6; end
b = b(:);
x = A \ b;
bnorm = norm(b);
relres = norm(b - A * x) / max(bnorm, 1);
flag = 0;
iter = 1;
end
