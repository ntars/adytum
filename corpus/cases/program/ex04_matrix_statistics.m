% Matrix statistics: normalise rows, column means, total variance.
A = [1 2 3; 4 5 6; 7 8 10];
means = mean(A);
centered = A - repmat(means, 3, 1);
v = sum(sum(centered .* centered)) / 6;
result = [means, v];
