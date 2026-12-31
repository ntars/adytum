function y = hermite(n, x)
% HERMITE  Physicists' Hermite polynomial H_n(x).
h0 = ones(size(x));
if n == 0
    y = h0;
    return;
end
h1 = 2 * x;
if n == 1
    y = h1;
    return;
end
for k = 2:n
    h2 = 2 * x .* h1 - 2 * (k - 1) * h0;
    h0 = h1;
    h1 = h2;
end
y = h1;
end
