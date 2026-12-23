t = table('A', [1;2;3], 'B', [4;5;6]);
u = varfun(@sum, t);
result = [u.A, u.B];
