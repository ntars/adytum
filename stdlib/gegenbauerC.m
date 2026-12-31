function y = gegenbauerC(n, lambda, x)
% GEGENBAUERC  Gegenbauer polynomial C_n^lambda(x).
c0 = ones(size(x));
if n == 0
    y = c0;
    return;
end
c1 = 2 * lambda * x;
if n == 1
    y = c1;
    return;
end
for k = 1:n-1
    c2 = (2 * (k + lambda) * x .* c1 - (k + 2 * lambda - 1) * c0) / (k + 1);
    c0 = c1;
    c1 = c2;
end
y = c1;
end
