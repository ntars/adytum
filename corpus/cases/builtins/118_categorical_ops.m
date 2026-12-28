c = categorical({'a', 'b', 'c'});
c2 = removecats(c, {'b'});
c3 = reordercats(c2, {'c', 'a'});
c4 = mergecats(c, {'a', 'b'}, 'ab');
result = double([numel(c2.Categories), strcmp(c2.Values{2}, '<undefined>'), ...
    strcmp(c3.Categories{1}, 'c'), strcmp(c4.Categories{1}, 'ab')]);
