function [C, info] = pidtune(sys, varargin)
% PIDTUNE  Tune a P/PI/PID/PIDF controller for a SISO plant.
%   C = PIDTUNE(SYS) tunes a PI controller with a 60 degree phase margin at
%   the plant gain-crossover frequency.  C = PIDTUNE(SYS, TYPE) selects TYPE
%   ('P', 'PI', 'PID' or 'PIDF').  C = PIDTUNE(SYS, TYPE, WC) designs at the
%   explicit crossover frequency WC rad/s.  A fourth options struct with
%   field PhaseMargin, or the name-value pair 'PhaseMargin', PM, sets the
%   target phase margin in degrees (default 60).
%
%   The self-authored loop-shaping rule matches the loop magnitude to 1 and
%   the loop phase to -180+PM at WC:
%     PI:   C = Kp + Ki/s
%     PID:  C = Kp + Ki/s + Kd*s  (integral/derivative split 0.25 rule)
%     PIDF: C = Kp + Ki/s + Kd*s/(Tf*s+1), Tf = 0.1/WC
%   [C, INFO] = PIDTUNE(...) also returns a struct with Type,
%   CrossoverFrequency, PhaseMargin, Kp, Ki, Kd, Tf and ClosedLoopStable.
if nargin < 1
    error('Adytum:InvalidArgument', 'pidtune: expected a plant descriptor');
end
[num, den] = pt_nd(sys);
type = 'PI';
wc = [];
pm = 60;
i = 1;
while i <= numel(varargin)
    v = varargin{i};
    if ischar(v) || isstring(v)
        key = char(v);
        if strcmpi(key, 'P') || strcmpi(key, 'PI') || strcmpi(key, 'PID') || strcmpi(key, 'PIDF')
            type = upper(key);
            i = i + 1;
        elseif strcmpi(key, 'PhaseMargin')
            if i + 1 > numel(varargin)
                error('Adytum:InvalidArgument', 'pidtune: PhaseMargin requires a value');
            end
            pm = varargin{i + 1};
            i = i + 2;
        else
            error('Adytum:InvalidArgument', 'pidtune: unknown option ''%s''', key);
        end
    elseif isstruct(v)
        if isfield(v, 'PhaseMargin')
            pm = v.PhaseMargin;
        end
        i = i + 1;
    elseif isnumeric(v)
        if ~isscalar(v) || ~isreal(v)
            error('Adytum:InvalidArgument', 'pidtune: WC must be a real scalar');
        end
        if ~isempty(wc)
            error('Adytum:InvalidArgument', 'pidtune: WC specified more than once');
        end
        wc = double(v);
        i = i + 1;
    else
        error('Adytum:InvalidArgument', 'pidtune: unsupported argument');
    end
end
if ~isnumeric(pm) || numel(pm) ~= 1 || ~isreal(pm) || ~isfinite(pm) || pm <= 0 || pm > 90
    error('Adytum:InvalidArgument', 'pidtune: PhaseMargin must be in (0, 90] degrees');
end
pm = double(pm);
if ~isempty(wc)
    if ~isfinite(wc) || wc <= 0
        error('Adytum:InvalidArgument', 'pidtune: WC must be finite and positive');
    end
end
if isempty(wc)
    wc = pt_pick_wc(num, den, type, pm);
end
if ~isfinite(wc) || wc <= 0
    error('Adytum:InvalidArgument', 'pidtune: cannot select a crossover frequency');
end
H = polyval(num, 1i * wc) / polyval(den, 1i * wc);
if H == 0 || ~isfinite(H)
    error('Adytum:InvalidArgument', 'pidtune: plant response is zero or infinite at WC');
end
ph = angle(H) * 180 / pi;
theta = pm - 180 - ph;
M = 1 / abs(H);
if strcmp(type, 'P')
    Kp = M;
    Ki = 0;
    Kd = 0;
    Tf = 0;
elseif strcmp(type, 'PI')
    if theta >= 0 || theta <= -89.9
        error('Adytum:InvalidArgument', 'pidtune: PI cannot realize the required phase at WC');
    end
    th = theta * pi / 180;
    Kp = M * cos(th);
    Ki = -M * wc * sin(th);
    Kd = 0;
    Tf = 0;
elseif strcmp(type, 'PID')
    if theta <= -89 || theta >= 89
        error('Adytum:InvalidArgument', 'pidtune: PID cannot realize the required phase at WC');
    end
    t = tan(theta * pi / 180);
    Kp = M / sqrt(1 + t * t);
    if t >= 0
        x = t + 0.25;
        y = 0.25;
    else
        x = 0.25;
        y = 0.25 - t;
    end
    Kd = Kp * x / wc;
    Ki = Kp * y * wc;
    Tf = 0;
elseif strcmp(type, 'PIDF')
    if theta <= -89 || theta >= 89
        error('Adytum:InvalidArgument', 'pidtune: PIDF cannot realize the required phase at WC');
    end
    t = tan(theta * pi / 180);
    f = 0.1;
    if t >= 0
        b = 0.25;
        a = (t + b) * (1 + f * f) / (1 - t * f);
    else
        b = 0.25 - t;
        a = 0.25 * (1 + f * f) / (1 - t * f);
    end
    R = 1 + a * f / (1 + f * f);
    Kp = M / (R * sqrt(1 + t * t));
    Kd = Kp * a / wc;
    Ki = Kp * b * wc;
    Tf = f / wc;
else
    error('Adytum:InvalidArgument', 'pidtune: unsupported controller type');
end
if ~(Kp >= 0) || ~(Ki >= 0) || ~(Kd >= 0) || ~(Tf >= 0)
    error('Adytum:InvalidArgument', 'pidtune: design produced negative gains');
end
C = pid(Kp, Ki, Kd, Tf);
if nargout >= 2
    Cc = freqresp(C, wc);
    loop = H * Cc;
    actual_pm = 180 + angle(loop) * 180 / pi;
    actual_pm = mod(actual_pm + 180, 360) - 180;
    if strcmp(type, 'P')
        cl_den = den;
    else
        ct = tf(C);
        cnum = ct.Num;
        cden = ct.Den;
        pnum = conv(num, cnum);
        pden = conv(den, cden);
        pad = numel(pden) - numel(pnum);
        if pad > 0
            pnum = [zeros(1, pad), pnum];
        elseif pad < 0
            pden = [zeros(1, -pad), pden];
        end
        cl_den = pden + pnum;
    end
    clp = roots(cl_den);
    stable = true;
    for j = 1:numel(clp)
        if real(clp(j)) >= -1e-9
            stable = false;
        end
    end
    info = struct('Type', type, 'CrossoverFrequency', wc, ...
        'PhaseMargin', actual_pm, 'Kp', Kp, 'Ki', Ki, 'Kd', Kd, ...
        'Tf', Tf, 'ClosedLoopStable', stable);
end
end

function [num, den] = pt_nd(sys)
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'pidtune: expected a plant descriptor');
end
tp = sys.Type;
if strcmp(tp, 'tf')
    num = sys.Num;
    den = sys.Den;
elseif strcmp(tp, 'zpk')
    [num, den] = zp2tf(sys.Z, sys.P, sys.K);
elseif strcmp(tp, 'ss')
    [num, den] = ss2tf(sys.A, sys.B, sys.C, sys.D, 1);
elseif strcmp(tp, 'pid')
    t = tf(sys);
    num = t.Num;
    den = t.Den;
else
    error('Adytum:InvalidArgument', 'pidtune: unsupported plant type');
end
if ~isnumeric(num) || ~isnumeric(den) || isempty(den) || isempty(num)
    error('Adytum:InvalidArgument', 'pidtune: invalid plant numerator or denominator');
end
num = num(:).';
den = den(:).';
while numel(num) > 1 && num(1) == 0
    num = num(2:end);
end
while numel(den) > 1 && den(1) == 0
    den = den(2:end);
end
if any(~isfinite(num)) || any(~isfinite(den)) || den(1) == 0
    error('Adytum:InvalidArgument', 'pidtune: plant coefficients must be finite');
end
end

function wc = pt_pick_wc(num, den, type, pm)
w = logspace(-3, 3, 1201);
H = polyval(num, 1i * w) ./ polyval(den, 1i * w);
mag = abs(H);
wc = 1;
found = false;
for i = 1:numel(w) - 1
    if mag(i) >= 1 && mag(i + 1) < 1
        wc = pt_bisect_mag(num, den, w(i), w(i + 1));
        found = true;
        break;
    end
end
if ~found
    for i = 1:numel(w) - 1
        if mag(i) < 1 && mag(i + 1) >= 1
            wc = pt_bisect_mag(num, den, w(i), w(i + 1));
            found = true;
            break;
        end
    end
end
if ~found
    rp = roots(den);
    mags = abs(rp);
    mags = mags(mags > 1e-9);
    if ~isempty(mags)
        wc = exp(mean(log(mags)));
    else
        wc = 1;
    end
end
if strcmp(type, 'P')
    return;
end
Hg = polyval(num, 1i * w) ./ polyval(den, 1i * w);
phg = unwrap(angle(Hg)) * 180 / pi;
theta = pm - 180 - phg;
[~, idx] = min(abs(log(w) - log(wc)));
if strcmp(type, 'PI')
    lo = -85;
    hi = -5;
else
    lo = -85;
    hi = 85;
end
if theta(idx) >= lo && theta(idx) <= hi
    return;
end
best = 0;
bestd = Inf;
for i = 1:numel(w)
    if theta(i) >= lo && theta(i) <= hi
        d = abs(log(w(i)) - log(wc));
        if d < bestd
            bestd = d;
            best = i;
        end
    end
end
if best == 0
    error('Adytum:InvalidArgument', 'pidtune: cannot meet the phase margin with this controller type');
end
wc = w(best);
end

function wc = pt_bisect_mag(num, den, a, b)
fa = abs(polyval(num, 1i * a) / polyval(den, 1i * a)) - 1;
for k = 1:80
    m = sqrt(a * b);
    fm = abs(polyval(num, 1i * m) / polyval(den, 1i * m)) - 1;
    if fa * fm <= 0
        b = m;
    else
        a = m;
        fa = fm;
    end
end
wc = sqrt(a * b);
end
