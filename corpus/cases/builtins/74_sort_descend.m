% Self-authored case: sort ascending/descending with dim and index output.
a = sort([3 1 2], 'descend');
[s, idx] = sort([3 1 2], 'descend');
b = sort([3 1 2; 9 4 6], 2);
c = sort([3 1 2; 9 4 6], 2, 'descend');
d = sort([1 NaN 3], 'descend');
result = [a(1), a(3), s(2), idx(1), b(2, 1), c(2, 3), isnan(d(3))];
