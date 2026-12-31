function Y = polyvalm(p, A)
% POLYVALM  Evaluate polynomial p with a square matrix argument.
n = numel(p) - 1;
m = size(A, 1);
Y = zeros(m, m);
I = eye(m);
for k = 1:numel(p)
    Y = Y + p(k) * (A ^ (n + 1 - k));
end
end
