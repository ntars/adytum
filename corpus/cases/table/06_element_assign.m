t = table('A', [1;2;3]);
t.A(2) = 99;
t(1, 1) = 7;
result = t.A';
