[X, map] = gray2ind([0 0.5 1], 3);
ok1 = X(1) == 0 && X(2) == 1 && X(3) == 2 && size(map, 1) == 3;
ok2 = abs(map(1, 1)) < 1e-12 && abs(map(3, 1) - 1) < 1e-12;
G = ind2gray(X, map);
ok3 = max(abs(G - [0 0.5 1])) < 1e-12;
B = imregionalmin([2 1 2; 1 0 1; 2 1 2]);
ok4 = B(2, 2) == 1 && B(1, 1) == 0;
result = double([ok1 ok2 ok3 ok4]);
