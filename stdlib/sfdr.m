function r = sfdr(x, fs)
% SFDR  Spurious-free dynamic range in dB.
% r = sfdr(x) returns 10*log10(P_fundamental/P_largest_spur), where the
% fundamental is the strongest non-DC bin and the spur is the strongest
% remaining positive-frequency bin. fs is accepted for compatibility.
if nargin < 2 || isempty(fs)
    fs = 1;
end
x = double(x(:));
n = numel(x);
if ~isreal(x) || any(~isfinite(x))
    error('Adytum:InvalidArgument', 'sfdr: expected a finite real signal');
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
pos = P(2:half + 1);
[fund, idx] = max(pos);
f = idx;
p = pos;
p(f) = 0;
spur = max(p);
if spur <= 1e-24 * fund
    r = Inf;
elseif fund <= 0
    r = NaN;
else
    r = 10 * log10(fund / spur);
end
end
