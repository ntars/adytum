t = table({'a';'b'}, [1;2], 'VariableNames', {'name', 'score'});
result = [strcmp(t.name{2}, 'b'), t.score(2), istable(t)];
