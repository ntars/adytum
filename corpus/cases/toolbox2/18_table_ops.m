T = table('A', [1; 2; 3], 'B', [4; 5; 6]);
s = struct('x', 5);
result = [height(T), width(T), sum(T.A), s.x];
