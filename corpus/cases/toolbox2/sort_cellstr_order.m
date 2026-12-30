s = sort({'bob', 'alice'});
d = sort({'b', 'a'}, 'descend');
result = double(strcmp(s{1}, 'alice') && strcmp(s{2}, 'bob') && strcmp(d{1}, 'b'));
