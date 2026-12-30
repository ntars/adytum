a = standardizeMissing([1 NaN 3], 0);
t2 = standardizeMissing(table([1; NaN], [1; 2], 'VariableNames', {'a', 'b'}), 0);
u = isundefined([1 NaN 3]);
result = [a, t2.a', double(u), double(isundefined('')), double(isundefined('<missing>'))];
