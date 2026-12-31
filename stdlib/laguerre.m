function y = laguerre(n, x)
% LAGUERRE  Laguerre polynomial L_n(x).
l0 = ones(size(x));
if n == 0
    y = l0;
    return;
end
l1 = 1 - x;
if n == 1
    y = l1;
    return;
end
for k = 2:n
    l2 = ((2 * k - 1 - x) .* l1 - (k - 1) * l0) / k;
    l0 = l1;
    l1 = l2;
end
y = l1;
end
