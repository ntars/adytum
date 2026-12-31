function y = filtfilt(b, a, x)
% FILTFILT  Zero-phase forward-backward filtering with steady-state
% initial conditions and odd reflection padding.
sz = size(x);
xv = x(:)';
na = numel(a); nb = numel(b);
m = max(na, nb) - 1;
if m == 0 || numel(xv) <= 1
    y = reshape(xv, sz);
    return;
end
scale = a(1);
bn = b / scale;
an = a / scale;
bp = zeros(1, m + 1); bp(1:nb) = bn;
ap = zeros(1, m + 1); ap(1:na) = an;
yss = sum(bn) / sum(an);
zi = zeros(m, 1);
zi(m) = bp(m + 1) - ap(m + 1) * yss;
for k = (m - 1):-1:1
    zi(k) = bp(k + 1) + zi(k + 1) - ap(k + 1) * yss;
end
L = min(3 * m, numel(xv) - 1);
if L > 0
    left = 2 * xv(1) - xv(L+1:-1:2);
    right = 2 * xv(end) - xv(end-1:-1:end-L);
    ext = [left, xv, right];
else
    ext = xv;
end
yf = filter(bn, an, ext, zi * ext(1));
rev = fliplr(yf);
y2 = filter(bn, an, rev, zi * rev(1));
yv = fliplr(y2);
if L > 0
    yv = yv(L+1:end-L);
end
y = reshape(yv, sz);
end
