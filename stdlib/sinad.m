function r = sinad(x, fs)
% SINAD  Signal-to-noise-and-distortion ratio in dB.
% r = sinad(x) uses the periodogram of a real signal: the strongest non-DC
% bin is the fundamental and noise+distortion is the remaining AC power.
% fs is accepted for signature compatibility and does not change the ratio.
if nargin < 2 || isempty(fs)
    fs = 1;
end
x = double(x(:));
n = numel(x);
if ~isreal(x) || any(~isfinite(x))
    error('Adytum:InvalidArgument', 'sinad: expected a finite real signal');
end
if n < 2
    r = NaN;
    return;
end
total = sum(x.^2);
if total == 0
    r = NaN;
    return;
end
X = fft(x.');
P = abs(X).^2 / n;
half = floor(n / 2);
[~, idx] = max(P(2:half + 1));
f = idx;
signal = P(f + 1);
if f ~= n / 2
    signal = signal + P(n - f + 1);
end
ac_total = total - P(1);
nd = ac_total - signal;
if nd <= 1e-24 * ac_total
    r = Inf;
elseif signal <= 0
    r = -Inf;
else
    r = 10 * log10(signal / nd);
end
end
