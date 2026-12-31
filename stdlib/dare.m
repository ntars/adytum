function [X, L] = dare(A, B, Q, R)
% DARE  Discrete-time algebraic Riccati equation solution (iteration).
n = size(A, 1);
if nargin < 4 || isempty(R), R = eye(size(B, 2)); end
X = Q;
for it = 1:1000
    K = inv(R + B' * X * B) * B' * X * A;
    Xn = A' * X * A - A' * X * B * K + Q;
    if norm(Xn - X) < 1e-12 * max(1, norm(X))
        X = Xn;
        break;
    end
    X = Xn;
end
if nargout > 1
    L = eig(A - B * (inv(R + B' * X * B) * B' * X * A));
end
end
