% Indexing: parentheses, braces, fields, dynamic fields, end and colon.
A = magic(3);
a = A(1, 2);
b = A(end, 1);
c = A(end-1, end);
d = A(:, 2);
e = A(1:2, :);
f = A(:);
g = A(:)';
C = {1, 'two'; 3, 'four'};
h = C{2, 2};
i = C{:, 1};
s.name = 'x';
j = s.name(1);
k = s.(name);
m = A([1 2]);
