function y = chebyshevU(n, x)
% CHEBYSHEVU  Chebyshev polynomial of the second kind U_n(x).
t0 = ones(size(x));
if n == 0
    y = t0;
    return;
end
t1 = 2 * x;
if n == 1
    y = t1;
    return;
end
for k = 2:n
    t2 = 2 * x .* t1 - t0;
    t0 = t1;
    t1 = t2;
end
y = t1;
end
