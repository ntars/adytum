A = [1 2; 3 4];
result = norm(A * inv(A) - eye(2));
