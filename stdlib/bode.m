function [mag, phase, wout] = bode(sys, w)
% BODE  Frequency response magnitude/phase for a tf/ss/zpk system.
if nargin < 2 || isempty(w)
    w = 10.^linspace(-2, 2, 101);
end
H = freqresp(sys, w);
mag = abs(H);
phase = angle(H) * 180 / pi;
wout = w;
if nargout == 0
    subplot(2, 1, 1);
    plot(w, 20 * log10(mag));
    subplot(2, 1, 2);
    plot(w, phase);
end
end
