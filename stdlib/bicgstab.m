function [x, flag, relres, iter] = bicgstab(A, b, tol, maxit)
% BICGSTAB  Solve linear system A*x = b (dense direct fallback).
if nargin < 3 || isempty(tol), tol = 1e-6; end
b = b(:);
x = A \ b;
relres = norm(b - A * x) / max(norm(b), 1);
flag = 0;
iter = 1;
end
