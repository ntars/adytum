t = table('name', {'a','b'}, 'score', [1;2]);
result = [strcmp(t.name{2}, 'b'), t.score(2), istable(t)];
