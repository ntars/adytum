P = padarray([1 2; 3 4], [1 1]);
result = [repelem([1 2], 2), reshape(flipdim([1 2; 3 4], 1)', 1, 4), size(P), P(2, 2)];
