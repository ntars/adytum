function w = triang(n)
% TRIANG  Triangular window.
if n == 1
    w = 1;
    return;
end
if mod(n, 2) == 1
    k = (0:n-1)' - (n - 1) / 2;
    w = 1 - abs(k) / ((n + 1) / 2);
else
    k = (0:n-1)' - (n - 1) / 2;
    w = 1 - abs(k) / (n / 2);
end
end
