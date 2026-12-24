% Self-authored case: struct array field assignment, growth and deletion.
s(1).a = 1;
s(2).a = 2;
w = struct('a', {1, 2});
w(2).a = 9;
w(3).a = 7;
u = struct();
u(1).a = 5;
u(2).a = 6;
w(2) = [];
result = [numel(s), s(2).a, numel(w), w(1).a, w(2).a, numel(u), u(2).a];
