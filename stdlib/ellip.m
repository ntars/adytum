function [b, a] = ellip(n, Rp, Rs, Wp, varargin)
% ELLIP  Elliptic (Cauer) digital filter design (lowpass/highpass/bandpass/bandstop).
%   [B, A] = ELLIP(N, RP, RS, WP) designs an Nth-order lowpass (or bandpass
%   when WP has two elements) elliptic filter with RP dB passband ripple and
%   RS dB stopband attenuation. WP is normalized to Nyquist (0 < WP < 1).
%   [B, A] = ELLIP(N, RP, RS, WP, FTYPE) accepts 'low', 'high', 'bandpass'
%   or 'bandstop'. With 's' as the final argument the analog prototype is
%   returned with WP in rad/s.

if nargin < 4
    error('Adytum:InvalidArgument', 'ellip: expected at least 4 arguments');
end
if ~isnumeric(n) || numel(n) ~= 1 || ~isfinite(n) || n < 1 || n ~= floor(n) || n > 20
    error('Adytum:InvalidArgument', 'ellip: n must be an integer in [1, 20]');
end
if ~isnumeric(Rp) || numel(Rp) ~= 1 || ~isfinite(Rp) || Rp <= 0
    error('Adytum:InvalidArgument', 'ellip: Rp must be positive and finite');
end
if ~isnumeric(Rs) || numel(Rs) ~= 1 || ~isfinite(Rs) || Rs <= 0 || Rs <= Rp
    error('Adytum:InvalidArgument', 'ellip: Rs must be positive and greater than Rp');
end
if ~isnumeric(Wp) || (numel(Wp) ~= 1 && numel(Wp) ~= 2) || any(~isfinite(Wp))
    error('Adytum:InvalidArgument', 'ellip: Wp must be a scalar or two-element vector');
end

ftype = '';
analog = false;
for k = 1:numel(varargin)
    arg = varargin{k};
    if ~(ischar(arg) || isstring(arg))
        error('Adytum:InvalidArgument', 'ellip: invalid optional argument');
    end
    opt = lower(char(arg));
    if strcmp(opt, 's')
        analog = true;
    elseif isempty(ftype) && (strcmp(opt, 'low') || strcmp(opt, 'high') || ...
                              strcmp(opt, 'bandpass') || strcmp(opt, 'bandstop'))
        ftype = opt;
    else
        error('Adytum:InvalidArgument', 'ellip: unknown ftype');
    end
end
if isempty(ftype)
    if numel(Wp) == 2
        ftype = 'bandpass';
    else
        ftype = 'low';
    end
end
if (strcmp(ftype, 'low') || strcmp(ftype, 'high')) && numel(Wp) ~= 1
    error('Adytum:InvalidArgument', 'ellip: low/high require a scalar Wp');
end
if (strcmp(ftype, 'bandpass') || strcmp(ftype, 'bandstop')) && numel(Wp) ~= 2
    error('Adytum:InvalidArgument', 'ellip: bandpass/bandstop require two edges');
end
if analog
    if any(Wp <= 0)
        error('Adytum:InvalidArgument', 'ellip: analog Wp must be positive');
    end
else
    if any(Wp <= 0) || any(Wp >= 1)
        error('Adytum:InvalidArgument', 'ellip: digital Wp must be in (0, 1)');
    end
    if numel(Wp) == 2 && Wp(1) >= Wp(2)
        error('Adytum:InvalidArgument', 'ellip: Wp edges must be increasing');
    end
end

[z, p, g] = ellip_proto(n, Rp, Rs);
bp = g;
ap = 1;
for k = 1:numel(z)
    bp = conv(bp, [1, -z(k)]);
end
for k = 1:numel(p)
    ap = conv(ap, [1, -p(k)]);
end
bp = real(bp);
ap = real(ap);
nz = numel(z);

if strcmp(ftype, 'low') || strcmp(ftype, 'high')
    if analog
        om = Wp(1);
    else
        om = tan(pi * Wp(1) / 2);
    end
    if strcmp(ftype, 'low')
        den = poly_scale_lp(ap, om, 0);
        num = [zeros(1, n - nz), poly_scale_lp(bp, om, n - nz)];
    else
        den = poly_scale_lp(fliplr(ap), om, 0);
        num = [fliplr(poly_scale_lp(bp, om, 0)), zeros(1, n - nz)];
    end
    if analog
        a = den;
        b = num;
        b = b / a(1);
        a = a / a(1);
        return;
    end
    a = real(bilinpoly(den, n));
    b = real(bilinpoly(num, n));
else
    edges = sort(Wp(:)');
    if analog
        om1 = edges(1);
        om2 = edges(2);
    else
        om1 = tan(pi * edges(1) / 2);
        om2 = tan(pi * edges(2) / 2);
    end
    om0 = sqrt(om1 * om2);
    B = om2 - om1;
    pb = [B, 0];
    pq = [1, 0, om0^2];
    if strcmp(ftype, 'bandpass')
        den = poly_subst(ap, pb, pq, n, n, true);
        num = poly_subst(bp, pb, pq, n, nz, true);
    else
        den = poly_subst(ap, pb, pq, n, n, false);
        num = poly_subst(bp, pb, pq, n, nz, false);
    end
    if analog
        a = den;
        b = num;
        b = b / a(1);
        a = a / a(1);
        return;
    end
    a = real(bilinpoly(den, 2 * n));
    b = real(bilinpoly(num, 2 * n));
end
b = b / a(1);
a = a / a(1);
end

function q = poly_scale_lp(p, om, extra)
% Multiply coefficient of s^(numel(p)-1-k) by om^(k+extra).
q = zeros(1, numel(p));
for k = 0:(numel(p) - 1)
    q(k + 1) = p(k + 1) * om^(k + extra);
end
end

function q = poly_subst(p, pb, pq, ntarget, nlocal, bp_flag)
% Substitute s -> (s^2+om0^2)/(B*s) (bandpass) or B*s/(s^2+om0^2)
% (bandstop), homogenized to degree ntarget in s.
q = 0;
for j = 0:nlocal
    if bp_flag
        term = p(j + 1) * poly_pow_mul(poly_pow(pb, ntarget - nlocal + j), ...
                                       poly_pow(pq, nlocal - j));
    else
        term = p(j + 1) * poly_pow_mul(poly_pow(pb, nlocal - j), ...
                                       poly_pow(pq, ntarget - nlocal + j));
    end
    q = poly_add(q, term);
end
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
m = max(numel(a), numel(b));
aa = zeros(1, m); bb = zeros(1, m);
aa(m - numel(a) + 1:end) = a;
bb(m - numel(b) + 1:end) = b;
c = aa + bb;
end

function [z, p, g] = ellip_proto(n, Rp, Rs)
% Analog normalized Cauer lowpass zeros, poles and gain (passband edge 1 rad/s).
eps2 = 10^(Rp / 10) - 1;
eps = sqrt(eps2);
ck1sq = eps2 / (10^(Rs / 10) - 1);
val0 = ellip_K(ck1sq);
val1 = ellip_K(1 - ck1sq);
m = ellip_deg(n, ck1sq);
capk = ellip_K(m);

js = (1 - mod(n, 2)):2:(n - 1);
z = [];
for jj = js
    [s, c, d] = ellip_J(jj * capk / n, m);
    if abs(s) > 1e-14
        zz = 1 / (sqrt(m) * s);
        z = [z, 1i * zz, -1i * zz];
    end
end

% Solve sc(u, 1-ck1sq) = 1/eps by bisection on [0, K(1-ck1sq)].
lo = 0; hi = val1; ineps = 1 / eps;
for it = 1:80
    mid = 0.5 * (lo + hi);
    [sn, cn] = ellip_J(mid, 1 - ck1sq);
    if cn * ineps - sn > 0
        lo = mid;
    else
        hi = mid;
    end
end
r = 0.5 * (lo + hi);
v0 = capk * r / (n * val0);
[sv, cv, dv] = ellip_J(v0, 1 - m);

p = [];
for jj = js
    [s, c, d] = ellip_J(jj * capk / n, m);
    pp = -(c * d * sv * cv + 1i * s * dv) / (1 - (d * sv)^2);
    p = [p, pp];
    if abs(imag(pp)) > 1e-12 * max(1, abs(pp))
        p = [p, conj(pp)];
    end
end

g = 1;
for k = 1:numel(p)
    g = g * (-p(k));
end
for k = 1:numel(z)
    g = g / (-z(k));
end
g = real(g);
if mod(n, 2) == 0
    g = g / sqrt(1 + eps2);
end
end

function K = ellip_K(m)
% Complete elliptic integral of the first kind (parameter m = k^2) via AGM.
a = 1; b = sqrt(1 - m);
for it = 1:50
    an = 0.5 * (a + b);
    bn = sqrt(a * b);
    a = an; b = bn;
    if abs(a - b) < 1e-15
        break;
    end
end
K = pi / (2 * a);
end

function m = ellip_deg(n, m1)
% Solve n*K(m)/K'(m) = K(m1)/K'(m1) using the nome theta expansion.
K1 = ellip_K(m1);
K1p = ellip_K(1 - m1);
q = exp(-pi * K1p / K1)^(1 / n);
num = 0;
for k = 0:7
    num = num + q^(k * (k + 1));
end
den = 1;
for k = 1:8
    den = den + 2 * q^(k * k);
end
m = 16 * q * (num / den)^4;
end

function [sn, cn, dn] = ellip_J(u, m)
% Jacobi elliptic functions sn, cn, dn via AGM descent (parameter m = k^2).
if m == 0
    sn = sin(u); cn = cos(u); dn = 1;
    return;
end
A = zeros(1, 50); C = zeros(1, 50);
A(1) = 1; B = sqrt(1 - m); C(1) = sqrt(m);
N = 1;
while N < 48 && C(N) > 1e-14
    a = A(N); b = B;
    A(N + 1) = 0.5 * (a + b);
    B = sqrt(a * b);
    C(N + 1) = 0.5 * (a - b);
    N = N + 1;
end
nit = N - 1;
phi = 2^nit * A(nit + 1) * u;
for i = nit:-1:1
    phi = 0.5 * (phi + asin(C(i + 1) / A(i + 1) * sin(phi)));
end
sn = sin(phi);
cn = cos(phi);
dn = sqrt(1 - m * sn^2);
end
