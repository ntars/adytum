function y = filter(b, a, x)
% FILTER  1-D digital filter (direct form II transposed).
b = b(:)';
a = a(:)';
if a(1) ~= 1
    b = b / a(1);
    a = a / a(1);
end
nb = numel(b);
na = numel(a);
m = max(nb, na) - 1;
bb = zeros(1, m + 1);
bb(1:nb) = b;
aa = zeros(1, m + 1);
aa(1:na) = a;
z = zeros(1, m);
y = zeros(size(x));
for n = 1:numel(x)
    xi = x(n);
    if m == 0
        y(n) = bb(1) * xi;
        continue;
    end
    yi = bb(1) * xi + z(1);
    for k = 1:m - 1
        z(k) = bb(k + 1) * xi + z(k + 1) - aa(k + 1) * yi;
    end
    z(m) = bb(m + 1) * xi - aa(m + 1) * yi;
    y(n) = yi;
end
end
