T = table('A', [1;2;3], 'B', [10;20;30]);
r = rowfun(@(a, b) a + b, T);
result = r';
