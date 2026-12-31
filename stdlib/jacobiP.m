function y = jacobiP(n, a, b, x)
% JACOBIP  Jacobi polynomial P_n^{(a,b)}(x).
p0 = ones(size(x));
if n == 0
    y = p0;
    return;
end
p1 = ((a - b) + (a + b + 2) * x) / 2;
if n == 1
    y = p1;
    return;
end
for k = 1:n-1
    c1 = (2*k + a + b + 1);
    c2 = (2*k + a + b);
    num = c1 * ((c2 * (c2 + 2) * x + a*a - b*b) .* p1) - 2 * (k + a) * (k + b) * (c2 + 2) * p0;
    den = 2 * (k + 1) * (k + a + b + 1) * c2;
    p2 = num / den;
    p0 = p1;
    p1 = p2;
end
y = p1;
end
