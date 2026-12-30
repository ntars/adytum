T = table([1; 2], [10; 20], [100; 200], 'VariableNames', {'id', 'a', 'b'});
M = mergevars(T, {'a', 'b'}, 'NewVariableName', 'ab');
P = splitvars(M, 'ab', 'NewVariableNames', {'a', 'b'});
result = [P.id', P.a', P.b', M.ab{1}, M.ab{2}];
