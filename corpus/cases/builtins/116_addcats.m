c = categorical({'a', 'b'});
c2 = addcats(c, {'c', 'a'});
result = double([numel(c2.Categories), numel(categories(c2)), numel(c.Categories)]);
