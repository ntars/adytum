function wc = getGainCrossover(sys, g)
% GETGAINCROSSOVER  Frequencies where the system gain equals g.
% w = getGainCrossover(sys, g) returns the positive frequencies where
% |H(jw)| = g, found by grid bracketing and bisection.
if nargin < 2 || isempty(g)
    error('Adytum:InvalidArgument', 'getGainCrossover: expected sys and gain g');
end
if ~(isstruct(sys) && isfield(sys, 'Type'))
    error('Adytum:InvalidArgument', 'getGainCrossover: expected a system descriptor');
end
if g <= 0
    error('Adytum:InvalidArgument', 'getGainCrossover: gain g must be positive');
end
wgrid = logspace(-5, 5, 2001);
mag = abs(freqresp(sys, wgrid));
f = mag - g;
wc = [];
for i = 1:numel(wgrid) - 1
    if f(i) == 0
        wc(end + 1) = wgrid(i);
    elseif f(i) * f(i + 1) < 0
        wc(end + 1) = bisect_gain(sys, g, wgrid(i), wgrid(i + 1));
    end
end
if f(end) == 0
    wc(end + 1) = wgrid(end);
end
end

function w = bisect_gain(sys, g, a, b)
fa = abs(freqresp(sys, a)) - g;
for k = 1:60
    m = sqrt(a * b);
    fm = abs(freqresp(sys, m)) - g;
    if fa * fm <= 0
        b = m;
    else
        a = m;
        fa = fm;
    end
end
w = sqrt(a * b);
end
