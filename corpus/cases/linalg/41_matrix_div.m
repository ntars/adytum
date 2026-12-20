A = [2 1; 1 3];
B = [5 10; 3 7];
X = B / A;
result = norm(X * A - B);
