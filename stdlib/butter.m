function [b, a] = butter(n, Wn, varargin)
% BUTTER  Digital Butterworth filter (lowpass/highpass/bandpass/bandstop).
if nargin < 1, n = 1; end
if nargin < 2, Wn = 0.5; end
opt = 'low';
if nargin >= 3 && (ischar(varargin{1}) || isstring(varargin{1}))
    opt = lower(char(varargin{1}));
end
if numel(Wn) == 2
    if strcmp(opt, 'stop')
        opt = 'bandstop';
    else
        opt = 'bandpass';
    end
end
if any(Wn <= 0) || any(Wn >= 1)
    error('Adytum:InvalidArgument', 'butter: Wn must be in (0, 1)');
end
% Normalized analog Butterworth denominator D_norm(s).
u = zeros(1, n);
for k = 1:n
    u(k) = exp(1i * pi * (2 * k + n - 1) / (2 * n));
end
c = real(poly(u));
if strcmp(opt, 'low')
    om = tan(pi * Wn / 2);
    den = c;
    for j = 0:n
        den(j + 1) = den(j + 1) * om^j;
    end
    num = om^n;
    a = real(bilinpoly(den, n));
    b = real(bilinpoly(num, n));
elseif strcmp(opt, 'high')
    om = tan(pi * Wn / 2);
    den = fliplr(c);
    for j = 0:n
        den(j + 1) = den(j + 1) * om^j;
    end
    num = zeros(1, n + 1); num(1) = 1;
    a = real(bilinpoly(den, n));
    b = real(bilinpoly(num, n));
elseif strcmp(opt, 'bandpass') || strcmp(opt, 'bandstop')
    om1 = tan(pi * min(Wn) / 2);
    om2 = tan(pi * max(Wn) / 2);
    om0 = sqrt(om1 * om2);
    B = om2 - om1;
    % polynomial powers (descending coefficients)
    pb = [B, 0];                 % B*s
    pq = [1, 0, om0^2];          % s^2 + om0^2
    den = 0;
    for j = 0:n
        term = c(j + 1) * poly_pow(pb, j) * 0 + 0;
        if strcmp(opt, 'bandpass')
            term = c(j + 1) * poly_pow_mul(poly_pow(pb, j), poly_pow(pq, n - j));
        else
            term = c(j + 1) * poly_pow_mul(poly_pow(pb, n - j), poly_pow(pq, j));
        end
        den = poly_add(den, term);
    end
    if strcmp(opt, 'bandpass')
        num = poly_pow(pb, n);
    else
        num = poly_pow(pq, n);
    end
    deg = 2 * n;
    a = real(bilinpoly(den, deg));
    b = real(bilinpoly(num, deg));
end
b = b / a(1);
a = a / a(1);
end

function q = poly_pow(p, k)
q = [1];
for i = 1:k
    q = conv(q, p);
end
end

function q = poly_pow_mul(p1, p2)
q = conv(p1, p2);
end

function c = poly_add(a, b)
n = max(numel(a), numel(b));
aa = zeros(1, n); bb = zeros(1, n);
aa(n - numel(a) + 1:end) = a;
bb(n - numel(b) + 1:end) = b;
c = aa + bb;
end
