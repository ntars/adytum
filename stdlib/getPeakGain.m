function [gpeak, fpeak] = getPeakGain(sys, tol)
% GETPEAKGAIN  Peak magnitude (H-infinity norm) of a SISO system.
% [gpeak, fpeak] = getPeakGain(sys) returns the peak gain and the
% frequency at which it occurs (0 when the peak is the DC gain).
if nargin < 2 || isempty(tol)
    tol = 1e-6;
end
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'getPeakGain: expected a system descriptor');
end
wgrid = logspace(-4, 4, 801);
mag = abs(freqresp(sys, wgrid));
[mx, idx] = max(mag);
dc = dcgain(sys);
if isfinite(dc) && abs(dc) >= mx
    gpeak = abs(dc);
    fpeak = 0;
    return;
end
lo = log(wgrid(max(idx - 1, 1)));
hi = log(wgrid(min(idx + 1, numel(wgrid))));
if hi > lo
    gr = (sqrt(5) - 1) / 2;
    for it = 1:80
        m1 = hi - gr * (hi - lo);
        m2 = lo + gr * (hi - lo);
        f1 = abs(freqresp(sys, exp(m1)));
        f2 = abs(freqresp(sys, exp(m2)));
        if f1 < f2
            lo = m1;
        else
            hi = m2;
        end
    end
    fpeak = exp((lo + hi) / 2);
    gpeak = abs(freqresp(sys, fpeak));
else
    fpeak = wgrid(idx);
    gpeak = mx;
end
if mx > gpeak
    gpeak = mx;
    fpeak = wgrid(idx);
end
if nargout < 2
    clear fpeak;
end
end
