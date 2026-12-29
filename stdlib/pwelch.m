function P = pwelch(x)
% PWELCH  Windowed periodogram estimate (single Hamming-windowed segment).
x = x(:);
n = numel(x);
k = (0:n - 1)';
w = 0.54 - 0.46 * cos(2 * pi * k / (n - 1));
P = periodogram(x .* w);
end
