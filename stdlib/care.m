function [X, L, G] = care(A, B, Q, R)
% CARE  Continuous-time algebraic Riccati equation solution.
n = size(A, 1);
if nargin < 4 || isempty(R), R = eye(size(B, 2)); end
Ri = inv(R);
H = [A, -B * Ri * B'; -Q, -A'];
[V, D] = eig(H);
ev = diag(D);
idx = find(real(ev) < 0);
V = V(:, idx);
U1 = V(1:n, :);
U2 = V(n+1:2*n, :);
X = real(U2 * inv(U1));
if nargout > 1
    L = real(eig(A - B * Ri * B' * X));
end
if nargout > 2
    G = B * Ri * B';
end
end
