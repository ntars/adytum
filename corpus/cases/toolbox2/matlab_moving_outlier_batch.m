ok1 = max(abs(movfun(@mean, [1 2 3 4], 3).' - [1.5 2 3 3.5])) < 1e-12;
ok2 = max(abs(movmad([1 2 100], 3).' - [0.5 1 49])) < 1e-12;
ok3 = max(abs(movrange([1 5 2 8], 3).' - [4 4 6 6])) < 1e-12;
y = filloutliers([1 2 100 3], 0);
ok4 = numel(y) == 4 && y(3) == 0 && y(1) == 1 && y(2) == 2;
result = double([ok1 ok2 ok3 ok4]);
