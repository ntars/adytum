L = watershed([1 2 1; 2 3 2; 1 2 1]);
X = [1 1; 2 2; 1 0; 0 1];
Y = [1; 1; -1; -1];
m = svmtrain(X, Y);
result = [L(1, 1), L(1, 3), L(3, 1), L(3, 3), round(m.w(1) * 100) / 100, round(m.b * 100) / 100];
