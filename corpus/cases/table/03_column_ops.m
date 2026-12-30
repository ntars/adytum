t = table([1;2], [3;4], 'VariableNames', {'A', 'B'});
t2 = renamevars(t, 'A', 'X');
t3 = removevars(t2, 'B');
t4 = addvars(t3, [5;6], 'C');
result = [t4.X', t4.C', width(t4), height(t4)];
