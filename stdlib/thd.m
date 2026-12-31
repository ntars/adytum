function r = thd(x, fs, n)
% THD  Total harmonic distortion in dBc.
% r = thd(x) returns 10*log10(P_harmonics/P_fundamental) for the strongest
% non-DC bin and its harmonics 2..n (default all orders below Nyquist).
% fs is accepted for signature compatibility; a pure sinusoid gives -Inf.
if nargin < 2 || isempty(fs)
    fs = 1;
end
x = double(x(:));
if ~isreal(x) || any(~isfinite(x))
    error('Adytum:InvalidArgument', 'thd: expected a finite real signal');
end
nlen = numel(x);
if nlen < 2
    r = NaN;
    return;
end
total = sum(x.^2);
if total == 0
    r = NaN;
    return;
end
X = fft(x.');
P = abs(X).^2 / nlen;
half = floor(nlen / 2);
[~, idx] = max(P(2:half + 1));
f = idx;
fund = P(f + 1);
if f ~= nlen / 2
    fund = fund + P(nlen - f + 1);
end
if fund <= 0
    r = NaN;
    return;
end
if nargin < 3 || isempty(n)
    nh = floor(half / f);
else
    nh = n;
end
mask = false(1, nlen);
for h = 2:nh
    k = mod(h * f, nlen);
    mask(k + 1) = true;
    if k ~= 0 && k ~= nlen / 2
        mask(nlen - k + 1) = true;
    end
end
harm = sum(P(mask));
if harm <= 1e-24 * fund
    r = -Inf;
else
    r = 10 * log10(harm / fund);
end
end
