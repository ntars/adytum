function w = kaiser(n, beta)
% KAISER  Kaiser window with parameter beta.
if nargin < 2, beta = 0.5; end
if n == 1
    w = 1;
    return;
end
k = (0:n-1)' / (n - 1);
arg = beta * sqrt(max(0, 1 - (2*k - 1).^2));
w = besseli(0, arg) / besseli(0, beta);
end
