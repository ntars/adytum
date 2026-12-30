m = containers.Map({'a', 'b'}, {1, 2});
v = values(m);
r = [double(isKey(m, 'b')), double(isKey(m, 'z')), numel(keys(m)), v{1}, m.Count];
m('c') = 3;
r2 = m.Count;
remove(m, 'a');
r3 = [double(isKey(m, 'a')), m.Count];
c = categorical({'a', 'b', 'a'});
result = [r, r2, r3, sum(c == 'a'), numel(categories(c)), countcats(c)];
