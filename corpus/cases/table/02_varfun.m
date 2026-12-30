t = table([1;2;3], [4;5;6], 'VariableNames', {'A', 'B'});
u = varfun(@sum, t);
result = [u.A, u.B];
