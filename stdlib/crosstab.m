function C = crosstab(x, y)
% CROSSTAB  Contingency table of two label vectors.
x = x(:); y = y(:);
ux = unique(x);
uy = unique(y);
C = zeros(numel(ux), numel(uy));
for i = 1:numel(x)
    a = find(ux == x(i), 1);
    b = find(uy == y(i), 1);
    C(a, b) = C(a, b) + 1;
end
end
