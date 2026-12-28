c = categorical({'a', 'b'});
result = double([iscategorical(c), iscategorical([1 2]), iscategorical(struct('a', 1))]);
