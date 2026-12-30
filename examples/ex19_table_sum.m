T = table([1;1;2], [10;20;30], 'VariableNames', {'G', 'V'});
S = groupsummary(T, 'G', 'sum');
result = S.sum_V';
