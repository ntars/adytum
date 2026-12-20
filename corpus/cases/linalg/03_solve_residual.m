A = [4 1 0; 1 3 1; 0 1 2];
b = [1; 2; 3];
x = A \ b;
result = norm(A * x - b);
