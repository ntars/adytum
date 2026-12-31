function r = snr(x, noise)
% SNR  Signal-to-noise ratio in dB.
% r = snr(x, noise) returns 10*log10(sum(|x(:)|.^2)/sum(|noise(:)|.^2)).
% r = snr(x) estimates the SNR of a real sinusoidal signal x from its
% periodogram: the strongest non-DC spectral bin is the fundamental and the
% first six harmonics (orders 0..5) are signal power; all other bins are
% noise. Zero noise gives Inf, and an all-zero input gives NaN.
if nargin < 2 || isempty(noise)
    r = snr_periodogram(x);
    return;
end
if numel(x) ~= numel(noise)
    error('Adytum:InvalidArgument', 'snr: x and noise must have the same number of elements');
end
x = x(:);
noise = noise(:);
px = sum(abs(x).^2);
pn = sum(abs(noise).^2);
if pn == 0
    if px == 0
        r = NaN;
    else
        r = Inf;
    end
elseif px == 0
    r = -Inf;
else
    r = 10 * log10(px / pn);
end
end

function r = snr_periodogram(x)
x = x(:);
n = numel(x);
if ~isreal(x) || any(~isfinite(x))
    error('Adytum:InvalidArgument', 'snr: one-argument form expects a finite real signal');
end
total = sum(x.^2);
if n < 2 || total == 0
    r = NaN;
    return;
end
X = fft(x.');
P = abs(X).^2 / n;
half = floor(n / 2);
[~, idx] = max(P(2:half + 1));
f = idx;
mask = false(1, n);
for h = 0:5
    k = mod(h * f, n);
    mask(k + 1) = true;
    if k ~= 0 && k ~= n / 2
        mask(n - k + 1) = true;
    end
end
sig = sum(P(mask));
noise_p = total - sig;
if noise_p <= 1e-24 * total
    r = Inf;
elseif sig <= 0
    r = -Inf;
else
    r = 10 * log10(sig / noise_p);
end
end
