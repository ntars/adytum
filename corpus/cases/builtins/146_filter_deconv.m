y = filter([1 1], 1, [1 2 3]);
[q, r] = deconv([1 2 1], [1 1]);
result = [y, q, r];
