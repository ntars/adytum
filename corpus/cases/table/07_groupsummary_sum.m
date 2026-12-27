T = table('G', [1;1;2;2;2], 'V', [10;20;30;40;50]);
S = groupsummary(T, 'G', 'sum');
result = [S.G', S.sum_V', height(S)];
