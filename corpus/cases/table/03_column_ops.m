t = table('A', [1;2], 'B', [3;4]);
t2 = renamevars(t, 'A', 'X');
t3 = removevars(t2, 'B');
t4 = addvars(t3, [5;6], 'C');
result = [t4.X', t4.C', width(t4), height(t4)];
