e1 = entropy([1 1 1 1]);
e2 = entropy([1 0 0 0]);
rng(42);
r = sort(randsample(10, 3));
result = [e1, e2, r];
