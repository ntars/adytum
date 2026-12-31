C = char(string({'a', 'bb'}));
ok1 = size(C, 1) == 2 && size(C, 2) == 2 && strcmp(C(1, :), 'a ') && strcmp(C(2, :), 'bb');
D = char(string({'x'; 'yz'}));
ok2 = size(D, 1) == 2 && size(D, 2) == 2 && strcmp(D(1, :), 'x ') && strcmp(D(2, :), 'yz');
S = char(string('hello'));
ok3 = size(S, 1) == 1 && size(S, 2) == 5 && strcmp(S, 'hello');
result = double([ok1 ok2 ok3]);
