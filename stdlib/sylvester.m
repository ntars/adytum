function X = sylvester(A, B, C)
% SYLVESTER  Solve the Sylvester equation A*X + X*B = C.
[m, m2] = size(A);
[n, n2] = size(B);
M = kron(eye(n), A) + kron(B.', eye(m));
x = M \ C(:);
X = reshape(x, m, n);
end
