A = [2 1; 1 2];
[V, D] = eig(A);
result = norm(A * V - V * D);
