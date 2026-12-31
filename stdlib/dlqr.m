function [K, S, e] = dlqr(A, B, Q, R)
% DLQR  Discrete-time LQR gain.
if nargin < 4 || isempty(R), R = eye(size(B, 2)); end
X = dare(A, B, Q, R);
K = inv(R + B' * X * B) * B' * X * A;
if nargout > 1, S = X; end
if nargout > 2, e = eig(A - B * K); end
end
