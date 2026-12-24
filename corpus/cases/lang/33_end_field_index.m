% Self-authored case: `end` inside indexed field expressions and slicing.
s.a = [1 2 3; 4 5 6];
v1 = s.a(end, 2);
v2 = s.a(1, 2:end);
A = [1 2 3; 4 5 6];
last = A(:, end);
B = A(:, 2:end);
s.a(end, 1) = 9;
result = [v1, numel(v2), last(2), size(B, 2), s.a(end, 1)];
