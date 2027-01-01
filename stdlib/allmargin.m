function S = allmargin(sys)
% ALLMARGIN  All stability margins and crossover frequencies of a SISO system.
%   S = allmargin(SYS) returns a struct with fields GainMargin,
%   GMFrequency, PhaseMargin, PMFrequency, DelayMargin, DMFrequency and
%   Stable. GainMargin is the absolute gain margin 1/|H(jw)| at each phase
%   crossover (where the phase is -180 deg); PhaseMargin is 180 + phase(H)
%   in degrees at each gain crossover (|H| = 1); DelayMargin is the phase
%   margin in radians divided by the gain crossover frequency (seconds).
%   Frequencies are in rad/s. Missing crossovers give Inf margins and NaN
%   frequencies. SYS may be a tf, ss, zpk or pid descriptor; the margins
%   are evaluated from the continuous-time frequency response H(jw).
if nargin < 1 || ~isstruct(sys) || ~isfield(sys, 'Type')
    error('Adytum:InvalidArgument', 'allmargin: expected a system descriptor');
end
if strcmp(sys.Type, 'ss')
    if size(sys.B, 2) ~= 1 || size(sys.C, 1) ~= 1
        error('Adytum:InvalidArgument', 'allmargin: only SISO systems are supported');
    end
elseif ~strcmp(sys.Type, 'tf') && ~strcmp(sys.Type, 'zpk') && ~strcmp(sys.Type, 'pid')
    error('Adytum:InvalidArgument', 'allmargin: unknown system type');
end
w = logspace(-6, 6, 4001);
H = freqresp(sys, w);
mag = abs(H);
dc = dcgain(sys);
gm_freq = zeros(1, 0);
gm_val = zeros(1, 0);
pm_freq = zeros(1, 0);
pm_val = zeros(1, 0);
% DC gain crossover at w = 0.
if isfinite(dc) && abs(abs(dc) - 1) < 1e-9
    pm_freq(end + 1) = 0;
    pm_val(end + 1) = wrap_pm(180 + angle(dc) * 180 / pi);
end
% DC phase crossover when the DC gain is negative.
if isfinite(dc) && real(dc) < 0
    gm_freq(end + 1) = 0;
    gm_val(end + 1) = 1 / abs(dc);
end
phi = unwrap(angle(H)) * 180 / pi;
for i = 1:numel(w)
    if mag(i) == 1
        phc = angle(H(i)) * 180 / pi;
        pm_freq(end + 1) = w(i);
        pm_val(end + 1) = wrap_pm(180 + phc);
    elseif i < numel(w) && (mag(i) - 1) * (mag(i + 1) - 1) < 0
        wc = bisect_mag(sys, 1, w(i), w(i + 1));
        phc = angle(freqresp(sys, wc)) * 180 / pi;
        phc = phc + 360 * round((phi(i) - phc) / 360);
        pm_freq(end + 1) = wc;
        pm_val(end + 1) = wrap_pm(180 + phc);
    end
end
for i = 1:numel(w)
    hi = imag(H(i));
    if hi == 0 && real(H(i)) < 0
        gm_freq(end + 1) = w(i);
        gm_val(end + 1) = 1 / abs(H(i));
    elseif i < numel(w) && hi * imag(H(i + 1)) < 0
        wc = bisect_imag(sys, w(i), w(i + 1));
        Hc = freqresp(sys, wc);
        if real(Hc) < 0
            gm_freq(end + 1) = wc;
            gm_val(end + 1) = 1 / abs(Hc);
        end
    end
end
S = struct();
if isempty(gm_val)
    S.GainMargin = Inf;
    S.GMFrequency = NaN;
else
    S.GainMargin = gm_val;
    S.GMFrequency = gm_freq;
end
if isempty(pm_val)
    S.PhaseMargin = Inf;
    S.PMFrequency = NaN;
    S.DelayMargin = NaN;
    S.DMFrequency = NaN;
else
    S.PhaseMargin = pm_val;
    S.PMFrequency = pm_freq;
    dm = zeros(size(pm_val));
    for k = 1:numel(pm_val)
        if pm_freq(k) == 0
            if pm_val(k) == 0
                dm(k) = 0;
            else
                dm(k) = Inf;
            end
        else
            dm(k) = pm_val(k) * pi / 180 / pm_freq(k);
        end
    end
    S.DelayMargin = dm;
    S.DMFrequency = pm_freq;
end
p = closed_loop_poles(sys);
S.Stable = logical(all(real(p) < 0));
end

function p = closed_loop_poles(sys)
if strcmp(sys.Type, 'tf')
    num = sys.Num;
    den = sys.Den;
    n = max(numel(num), numel(den));
    num = [zeros(1, n - numel(num)), num];
    den = [zeros(1, n - numel(den)), den];
    p = roots(den + num);
elseif strcmp(sys.Type, 'zpk')
    if isempty(sys.Z)
        num = sys.K;
    else
        num = sys.K * poly(sys.Z);
    end
    if isempty(sys.P)
        den = 1;
    else
        den = poly(sys.P);
    end
    n = max(numel(num), numel(den));
    num = [zeros(1, n - numel(num)), num];
    den = [zeros(1, n - numel(den)), den];
    p = roots(den + num);
elseif strcmp(sys.Type, 'pid')
    if isfield(sys, 'Tf') && sys.Tf > 0
        tfv = sys.Tf;
        num = [(sys.Kp * tfv + sys.Kd), (sys.Kp + sys.Ki * tfv), sys.Ki];
        den = [tfv, 1, 0];
    else
        num = [sys.Kd, sys.Kp, sys.Ki];
        den = [1, 0];
    end
    n = max(numel(num), numel(den));
    num = [zeros(1, n - numel(num)), num];
    den = [zeros(1, n - numel(den)), den];
    p = roots(den + num);
elseif strcmp(sys.Type, 'ss')
    if isempty(sys.A)
        p = zeros(0, 1);
    else
        Acl = sys.A - sys.B * inv(1 + sys.D) * sys.C;
        p = eig(Acl);
    end
else
    error('Adytum:InvalidArgument', 'allmargin: unknown system type');
end
end

function y = wrap_pm(x)
y = mod(x + 180, 360) - 180;
if y == -180
    y = 180;
end
end

function w = bisect_mag(sys, target, a, b)
fa = abs(freqresp(sys, a)) - target;
for k = 1:60
    m = sqrt(a * b);
    fm = abs(freqresp(sys, m)) - target;
    if fa * fm <= 0
        b = m;
    else
        a = m;
        fa = fm;
    end
end
w = sqrt(a * b);
end

function w = bisect_imag(sys, a, b)
fa = imag(freqresp(sys, a));
for k = 1:60
    m = sqrt(a * b);
    fm = imag(freqresp(sys, m));
    if fa * fm <= 0
        b = m;
    else
        a = m;
        fa = fm;
    end
end
w = sqrt(a * b);
end
