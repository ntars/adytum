T = table([1; 2], [3; 4], [5; 6], 'VariableNames', {'A', 'B', 'C'});
T2 = movevars(T, 'A', 'After', 'C');
ok1 = strcmp(T2.Properties.VariableNames{1}, 'B') && strcmp(T2.Properties.VariableNames{2}, 'C') && strcmp(T2.Properties.VariableNames{3}, 'A');
ok2 = T2.B(1) == 3 && T2.C(1) == 5 && T2.A(1) == 1;
T3 = movevars(T, 'C', 'Before', 'A');
ok3 = strcmp(T3.Properties.VariableNames{1}, 'C') && strcmp(T3.Properties.VariableNames{2}, 'A') && strcmp(T3.Properties.VariableNames{3}, 'B');
T4 = convertvars(T, {'A', 'B'}, 'single');
ok4 = strcmp(class(T4.A), 'single') && strcmp(class(T4.B), 'single') && strcmp(class(T4.C), 'double') && double(T4.A(2)) == 2;
result = double([ok1 ok2 ok3 ok4]);
