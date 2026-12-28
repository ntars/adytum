b = bounds([3 1 4]);
r = rescale([1 2 3]);
d = discretize([0 1 2.5 3 5], [0 2 5]);
result = [b, r, double(isdiag(eye(3))), double(istriu(triu(ones(3)))), ...
    double(istril(tril(ones(3)))), double(istriu(eye(3) + 1)), d];
