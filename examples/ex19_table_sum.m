T = table('G', [1;1;2], 'V', [10;20;30]);
S = groupsummary(T, 'G', 'sum');
result = S.sum_V';
