a = movmean([1 2 3 4 5], 3);
b = nanmean([1 NaN 5 9]);
c = nanstd([1 NaN 3 5]);
result = [a(1), a(3), a(5), b, c];
