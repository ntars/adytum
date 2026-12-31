function [Gm, Pm, Wcg, Wcp] = margin(sys)
% MARGIN  Gain and phase margins of a SISO system.
% [Gm, Pm, Wcg, Wcp] = margin(sys) returns the absolute gain margin, the
% phase margin in degrees, and the phase/gain crossover frequencies.
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'margin: expected a system descriptor');
end
w = logspace(-4, 4, 801);
H = freqresp(sys, w);
mag = abs(H);
phu = unwrap(angle(H)) * 180 / pi;
Gm = Inf;
Pm = Inf;
Wcg = NaN;
Wcp = NaN;
% Gain crossovers: |H(jw)| = 1.
for i = 1:numel(w) - 1
    wc = NaN;
    if mag(i) == 1
        wc = w(i);
    elseif (mag(i) - 1) * (mag(i + 1) - 1) < 0
        wc = bisect_mag(sys, 1, w(i), w(i + 1));
    end
    if ~isnan(wc)
        phc = angle(freqresp(sys, wc)) * 180 / pi;
        phc = phc + 360 * round((phu(i) - phc) / 360);
        pm = mod(180 + phc + 180, 360) - 180;
        if pm == -180
            pm = 180;
        end
        if pm < Pm
            Pm = pm;
            Wcp = wc;
        end
    end
end
% A DC gain of magnitude 1 is a gain crossover at w = 0.
if isnan(Wcp)
    dc = dcgain(sys);
    if isfinite(dc) && abs(abs(dc) - 1) < 1e-9
        ph0 = angle(dc) * 180 / pi;
        pm0 = mod(180 + ph0 + 180, 360) - 180;
        if pm0 == -180
            pm0 = 180;
        end
        Pm = pm0;
        Wcp = 0;
    end
end
% Phase crossovers: Im H = 0 with Re H < 0 (phase = -180 deg mod 360).
best = Inf;
for i = 1:numel(w) - 1
    wc = NaN;
    if imag(H(i)) == 0 && real(H(i)) < 0
        wc = w(i);
    elseif imag(H(i)) * imag(H(i + 1)) < 0
        cand = bisect_imag(sys, w(i), w(i + 1));
        Hc = freqresp(sys, cand);
        if real(Hc) < 0
            wc = cand;
        end
    end
    if ~isnan(wc)
        Hc = freqresp(sys, wc);
        gm_abs = 1 / abs(Hc);
        if gm_abs < best
            best = gm_abs;
            Gm = gm_abs;
            Wcg = wc;
        end
    end
end
if nargout == 0
    bode(sys);
    title(sprintf('Gm = %.4g (%.3g rad/s), Pm = %.4g deg (%.3g rad/s)', Gm, Wcg, Pm, Wcp));
    clear Gm Pm Wcg Wcp;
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
