function h = bodeplot(sys, w)
% BODEPLOT  Bode magnitude/phase plot of a SISO system (headless).
%   H = BODEPLOT(SYS) draws magnitude (dB) and unwrapped phase (deg) versus
%   log frequency on a default grid 10.^(-2:0.04:2) rad/s.  H is a struct
%   with fields Type ('bodeplot'), Frequency, Magnitude (dB), Phase (deg)
%   and Figure.  H = BODEPLOT(SYS, W) evaluates the response at the positive
%   frequency vector W.  SYS may be a tf, ss, zpk or pid descriptor.
if nargin < 1
    error('Adytum:InvalidArgument', 'bodeplot: expected a system descriptor');
end
if ~isstruct(sys) || ~isfield(sys, 'Type')
    error('Adytum:InvalidArgument', 'bodeplot: expected a system descriptor');
end
if nargin < 2 || isempty(w)
    w = 10.^(-2:0.04:2);
else
    if ~isnumeric(w) || isempty(w) || ~isvector(w) || ~isreal(w)
        error('Adytum:InvalidArgument', 'bodeplot: frequency grid must be a real numeric vector');
    end
    if any(~isfinite(w)) || any(w <= 0)
        error('Adytum:InvalidArgument', 'bodeplot: frequencies must be finite and positive');
    end
    w = double(w(:).');
end
H = freqresp(sys, w);
mag = 20 * log10(abs(H));
phase = unwrap(angle(H)) * 180 / pi;
fig = figure;
subplot(2, 1, 1);
plot(log10(w), mag);
grid on;
title('Bode Diagram');
ylabel('Magnitude (dB)');
subplot(2, 1, 2);
plot(log10(w), phase);
grid on;
xlabel('Frequency (rad/s)');
ylabel('Phase (deg)');
h = struct('Type', 'bodeplot', 'Frequency', w, 'Magnitude', mag, ...
    'Phase', phase, 'Figure', fig);
end
