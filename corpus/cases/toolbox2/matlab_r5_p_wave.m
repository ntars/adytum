% cat with empty arrays (P01).
x1 = cat(1, [], 1);
ok1 = isequal(size(x1), [1 1]) && x1 == 1;
x2 = cat(1, [], [1 2]);
ok2 = isequal(size(x2), [1 2]) && isequal(x2, [1 2]);
x3 = cat(2, [], [1 2]);
ok3 = isequal(size(x3), [1 2]) && isequal(x3, [1 2]);
result = [ok1 ok2 ok3];
