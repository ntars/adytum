A = [1 1; 1 2; 1 3];
b = [1; 2; 2];
x = A \ b;
result = norm(A * x - b);
