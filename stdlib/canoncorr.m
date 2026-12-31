function [A, B, r, U, V] = canoncorr(X, Y)
% CANONCORR  Canonical correlation analysis of two data matrices.
% [A,B,r,U,V] = canoncorr(X,Y) centers the columns of X and Y, finds
% canonical coefficients A (p-by-d) and B (q-by-d) and canonical
% correlations r (1-by-d, descending). U = Xc*A and V = Yc*B are the
% canonical variates, normalized so that U'*U = V'*V = I and U'*V = diag(r).
if nargin < 2
  error('Adytum:InvalidArgument', 'canoncorr: requires two data matrices');
end
X = double(X);
Y = double(Y);
[n, p] = size(X);
[n2, q] = size(Y);
if n ~= n2
  error('Adytum:InvalidArgument', 'canoncorr: X and Y must have the same number of rows');
end
if n < 2
  error('Adytum:InvalidArgument', 'canoncorr: need at least two observations');
end
Xc = X - repmat(mean(X, 1), n, 1);
Yc = Y - repmat(mean(Y, 1), n, 1);
[Ux, Sx, Vx] = svd(Xc);
[Uy, Sy, Vy] = svd(Yc);
sx = reshape(svd(Xc), [], 1);
sy = reshape(svd(Yc), [], 1);
if isempty(sx) || max(sx) == 0 || isempty(sy) || max(sy) == 0
  error('Adytum:InvalidArgument', 'canoncorr: X and Y must be nonconstant');
end
rx = sum(sx > 1e-12 * max(sx));
ry = sum(sy > 1e-12 * max(sy));
rx = max(1, min(rx, min(numel(sx), p)));
ry = max(1, min(ry, min(numel(sy), q)));
Ux = Ux(:, 1:rx);
Vx = Vx(:, 1:rx);
sx = reshape(sx(1:rx), [], 1);
Uy = Uy(:, 1:ry);
Vy = Vy(:, 1:ry);
sy = reshape(sy(1:ry), [], 1);
C = Ux' * Uy;
[Uc, Sc, Vc] = svd(C);
d = min(rx, ry);
rc = diag(Sc);
r = reshape(rc(1:d), 1, d);
Uc = Uc(:, 1:d);
Vc = Vc(:, 1:d);
A = Vx * diag(1 ./ sx) * Uc;
B = Vy * diag(1 ./ sy) * Vc;
U = Ux * Uc;
V = Uy * Vc;
end
