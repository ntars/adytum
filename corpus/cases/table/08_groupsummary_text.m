T = table({'a';'b';'a'}, [1;2;3], 'VariableNames', {'G', 'V'});
S = groupsummary(T, 'G', 'mean');
result = [S.mean_V', double(strcmp(S.G{1}, 'a'))];
