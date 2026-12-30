ct = {'a', 'b'};
ct2 = ct';
result = double(isequal(size(ct2), [2 1]) && strcmp(ct2{2}, 'b'));
