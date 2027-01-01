function [b, a] = besself(n, Wo, opt)
% BESSELF  Analog Bessel low-pass/high-pass/band-pass/band-stop filter.
%   [B, A] = BESSELF(N, Wo) returns the analog transfer function of an
%   order-N Bessel low-pass filter with frequency scale Wo rad/s.  The
%   denominator is the reverse Bessel polynomial scaled so that
%     P_N(s) = s^N + c1*Wo*s^(N-1) + ... + cN*Wo^N
%   with DC gain 1 (N=1 gives Wo/(s+Wo); N=2 gives 3Wo^2/(s^2+3Wo*s+3Wo^2)).
%   [B, A] = BESSELF(N, Wo, 'high') designs a high-pass filter, and a
%   two-element Wo = [W1 W2] selects band-pass (or band-stop with 'stop')
%   using the standard low-pass to band transformations.
if nargin < 1 || isempty(n)
    n = 1;
end
if nargin < 2 || isempty(Wo)
    Wo = 1;
end
if ~isnumeric(n) || numel(n) ~= 1 || ~isreal(n) || ~isfinite(n) || n < 1 || n ~= floor(n)
    error('Adytum:InvalidArgument', 'besself: order must be a positive integer');
end
n = double(n);
if ~isnumeric(Wo) || isempty(Wo) || ~isreal(Wo) || any(~isfinite(Wo)) || any(Wo <= 0)
    error('Adytum:InvalidArgument', 'besself: Wo must be positive');
end
Wo = double(Wo(:).');
if numel(Wo) > 2
    error('Adytum:InvalidArgument', 'besself: Wo must be a scalar or two-element vector');
end
ftype = 'low';
if nargin >= 3 && ~isempty(opt)
    if ~(ischar(opt) || isstring(opt))
        error('Adytum:InvalidArgument', 'besself: filter type must be text');
    end
    ftype = lower(char(opt));
end
if numel(Wo) == 2
    if ~strcmp(ftype, 'stop') && ~strcmp(ftype, 'bandstop') && ...
            ~strcmp(ftype, 'low') && ~strcmp(ftype, 'lowpass') && ...
            ~strcmp(ftype, 'bandpass') && ~strcmp(ftype, 'band')
        error('Adytum:InvalidArgument', 'besself: invalid band filter type');
    end
    if Wo(1) >= Wo(2)
        error('Adytum:InvalidArgument', 'besself: band edges must satisfy W1 < W2');
    end
    if strcmp(ftype, 'stop') || strcmp(ftype, 'bandstop')
        mode = 'bandstop';
    else
        mode = 'bandpass';
    end
else
    if strcmp(ftype, 'high') || strcmp(ftype, 'highpass')
        mode = 'high';
    elseif strcmp(ftype, 'low') || strcmp(ftype, 'lowpass')
        mode = 'low';
    else
        error('Adytum:InvalidArgument', 'besself: unsupported filter type');
    end
end
% Reverse Bessel polynomial coefficients (descending powers of p), leading 1.
c = zeros(1, n + 1);
for k = 1:n + 1
    j = k - 1;
    c(k) = bf_fact(2 * n - j) / (2 ^ (n - j) * bf_fact(n - j) * bf_fact(j));
end
% The loop builds ascending-power coefficients; store descending (leading 1).
c = fliplr(c);
% c(k) multiplies p^(n-k+1); c(1)=1, c(n+1)=constant term.
if strcmp(mode, 'low')
    a = zeros(1, n + 1);
    for k = 1:n + 1
        a(k) = c(k) * Wo(1) ^ (k - 1);
    end
    b = zeros(1, n + 1);
    b(n + 1) = a(n + 1);
elseif strcmp(mode, 'high')
    cn = c(n + 1);
    a = zeros(1, n + 1);
    for k = 1:n + 1
        a(k) = c(n + 2 - k) * Wo(1) ^ (k - 1) / cn;
    end
    b = zeros(1, n + 1);
    b(1) = 1;
elseif strcmp(mode, 'bandpass') || strcmp(mode, 'bandstop')
    w0 = sqrt(Wo(1) * Wo(2));
    B = Wo(2) - Wo(1);
    pb = [B, 0];
    pq = [1, 0, w0 * w0];
    den = 0;
    for k = 1:n + 1
        if strcmp(mode, 'bandpass')
            term = c(k) * conv(bf_pow(pq, n - k + 1), bf_pow(pb, k - 1));
        else
            term = c(k) * conv(bf_pow(pb, n - k + 1), bf_pow(pq, k - 1));
        end
        den = bf_add(den, term);
    end
    if strcmp(mode, 'bandpass')
        num = c(n + 1) * bf_pow(pb, n);
    else
        num = c(n + 1) * bf_pow(pq, n);
    end
    b = num;
    a = den;
end
if a(1) == 0
    error('Adytum:NumericalFailure', 'besself: degenerate denominator');
end
if numel(b) < numel(a)
    b = [zeros(1, numel(a) - numel(b)), b];
end
b = b / a(1);
a = a / a(1);
end

function f = bf_fact(k)
f = 1;
for i = 2:k
    f = f * i;
end
end

function q = bf_pow(p, k)
q = 1;
for i = 1:k
    q = conv(q, p);
end
end

function c = bf_add(a, b)
m = max(numel(a), numel(b));
aa = zeros(1, m);
bb = zeros(1, m);
aa(m - numel(a) + 1:m) = a;
bb(m - numel(b) + 1:m) = b;
c = aa + bb;
end
