T = table([1;1;2;2;2], [10;20;30;40;50], 'VariableNames', {'G', 'V'});
S = groupsummary(T, 'G', 'sum');
result = [S.G', S.sum_V', height(S)];
