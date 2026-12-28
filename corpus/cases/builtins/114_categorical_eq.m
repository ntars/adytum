c = categorical({'a', 'b', 'a'});
x = c == 'a';
y = c ~= 'a';
result = double([sum(x), sum(y), numel(x)]);
