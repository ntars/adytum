function [K, S, e] = lqr(A, B, Q, R)
% LQR  Linear-quadratic regulator gain via continuous Riccati equation.
if nargin < 4 || isempty(R), R = eye(size(B, 2)); end
X = care(A, B, Q, R);
K = R \ (B' * X);
if nargout > 1, S = X; end
if nargout > 2, e = eig(A - B * K); end
end
