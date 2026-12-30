T = table([1;2], [3;4], 'VariableNames', {'A', 'B'});
result = [height(T), width(T), T.A(2), T.B(1)];
