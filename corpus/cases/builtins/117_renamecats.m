c = categorical({'a', 'b'});
c2 = renamecats(c, 'a', 'x');
result = double([strcmp(c2.Values{1}, 'x'), strcmp(c2.Categories{1}, 'x'), strcmp(c.Values{1}, 'a')]);
