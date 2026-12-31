function y = chirp(t, f0, t1, f1, method, phi)
% CHIRP  Swept-frequency cosine signal.
% y = chirp(t, f0, t1, f1) has instantaneous frequency f0 at t = 0 and
% f1 at t = t1, with method 'linear' (default), 'quadratic', or
% 'logarithmic'. Optional phi is the initial phase in degrees.
if nargin < 4
    error('Adytum:InvalidArgument', 'chirp: expected (t, f0, t1, f1)');
end
if nargin < 5 || isempty(method)
    method = 'linear';
end
if nargin < 6 || isempty(phi)
    phi = 0;
end
if t1 == 0
    error('Adytum:InvalidArgument', 'chirp: t1 must be nonzero');
end
td = double(t);
psi = phi * pi / 180;
if strcmp(method, 'linear')
    phase = 2 * pi * (f0 * td + (f1 - f0) * td.^2 / (2 * t1));
elseif strcmp(method, 'quadratic')
    phase = 2 * pi * (f0 * td + (f1 - f0) * td.^3 / (3 * t1^2));
elseif strcmp(method, 'logarithmic')
    if f0 <= 0 || f1 <= 0
        error('Adytum:InvalidArgument', 'chirp: logarithmic chirp requires f0 > 0 and f1 > 0');
    end
    if f0 == f1
        phase = 2 * pi * f0 * td;
    else
        r = log(f1 / f0);
        phase = 2 * pi * f0 * t1 / r * (exp(r * td / t1) - 1);
    end
else
    error('Adytum:InvalidArgument', 'chirp: unknown method');
end
y = cos(phase + psi);
end
