function y = associatedLaguerre(n, alpha, x)
% ASSOCIATEDLAGUERRE  Generalized Laguerre polynomial L_n^alpha(x).
l0 = ones(size(x));
if n == 0
    y = l0;
    return;
end
l1 = 1 + alpha - x;
if n == 1
    y = l1;
    return;
end
for k = 1:n-1
    l2 = ((2*k + alpha + 1 - x) .* l1 - (k + alpha) * l0) / (k + 1);
    l0 = l1;
    l1 = l2;
end
y = l1;
end
