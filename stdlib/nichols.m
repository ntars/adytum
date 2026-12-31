function h = nichols(sys, w)
% NICHOLS  Nichols chart (open-loop phase vs magnitude).
if nargin < 2 || isempty(w)
    w = 10.^linspace(-2, 2, 200);
end
H = freqresp(sys, w);
h = plot(angle(H) * 180 / pi, 20 * log10(abs(H)));
end
