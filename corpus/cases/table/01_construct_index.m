t = table('A', [1;2;3], 'B', [4;5;6]);
r = t(2, :);
result = [r.A, r.B];
