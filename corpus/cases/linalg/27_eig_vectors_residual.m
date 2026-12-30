P = [1 1 0; 0 1 1; 1 0 1];
A = P * diag([1 2 3]) * inv(P);
[V, D] = eig(A);
result = norm(A * V - V * D, 'fro') <= 1e-9 * norm(A, 'fro');
