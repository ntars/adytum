function h = nyquist(sys, w)
% NYQUIST  Nyquist frequency-response plot.
if nargin < 2 || isempty(w)
    w = 10.^linspace(-2, 2, 200);
end
H = freqresp(sys, w);
h = plot(real(H), imag(H));
end
