A = [1 2; 3 4; 5 6];
P = pinv(A);
result = norm(A * P * A - A);
