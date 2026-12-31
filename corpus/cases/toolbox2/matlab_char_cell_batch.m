C = char({'a', 'bb'});
ok1 = strcmp(class(C), 'char') && size(C, 1) == 2 && size(C, 2) == 2;
ok2 = strcmp(C(1, :), 'a ');
ok3 = strcmp(C(2, :), 'bb');
D = char({'x'; 'yz'});
ok4 = size(D, 1) == 2 && size(D, 2) == 2 && strcmp(D(2, :), 'yz');
result = double([ok1 ok2 ok3 ok4]);
