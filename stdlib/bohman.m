function w = bohman(n)
% BOHMAN  Bohman window.
if n == 1
    w = 0;
    return;
end
x = abs(2 * (0:n-1)' / (n - 1) - 1);
w = (1 - x) .* cos(pi * x) + (1 / pi) * sin(pi * x);
w(1) = 0; w(end) = 0;
end
