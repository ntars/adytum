T = table([1; 2; 3], [4; 5; 6], 'VariableNames', {'A', 'B'});
s = struct('x', 5);
result = [height(T), width(T), sum(T.A), s.x];
