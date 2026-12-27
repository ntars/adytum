T = table('G', {'a';'b';'a'}, 'V', [1;2;3]);
S = groupsummary(T, 'G', 'mean');
result = [S.mean_V', double(strcmp(S.G{1}, 'a'))];
