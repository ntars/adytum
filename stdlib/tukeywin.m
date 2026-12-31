function w = tukeywin(n, r)
% TUKEYWIN  Tukey (tapered cosine) window.
if nargin < 2, r = 0.5; end
if n == 1
    w = 1;
    return;
end
t = (0:n-1)' / (n - 1);
w = ones(n, 1);
if r > 0
    p = r / 2;
    lo = t < p;
    hi = t > 1 - p;
    w(lo) = 0.5 * (1 + cos(pi * (2 * t(lo) / r - 1)));
    w(hi) = 0.5 * (1 + cos(pi * (2 * t(hi) / r - 2 * (1 / r) + 1)));
end
end
