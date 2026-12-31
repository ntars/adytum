function fb = bandwidth(sys, drop)
% BANDWIDTH  First frequency where the gain drops drop dB below DC gain.
% fb = bandwidth(sys) uses drop = 3 dB; fb = bandwidth(sys, drop) uses the
% specified attenuation in dB.
if nargin < 2 || isempty(drop)
    drop = 3;
end
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'bandwidth: expected a system descriptor');
end
dc = dcgain(sys);
if ~isfinite(dc) || dc == 0
    fb = NaN;
    return;
end
target = abs(dc) * 10^(-drop / 20);
wgrid = logspace(-8, 8, 321);
mag = abs(freqresp(sys, wgrid));
idx = find(mag < target, 1);
if isempty(idx)
    fb = Inf;
    return;
end
if idx == 1
    a = wgrid(1) / 100;
    fa = abs(freqresp(sys, a)) - target;
    if fa <= 0
        fb = 0;
        return;
    end
    b = wgrid(1);
else
    a = wgrid(idx - 1);
    b = wgrid(idx);
end
for k = 1:60
    m = sqrt(a * b);
    if abs(freqresp(sys, m)) < target
        b = m;
    else
        a = m;
    end
end
fb = sqrt(a * b);
end
