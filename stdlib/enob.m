function r = enob(x, fs)
% ENOB  Effective number of bits from SINAD: (SINAD - 1.76)/6.02.
if nargin < 2 || isempty(fs)
    fs = 1;
end
s = sinad(x, fs);
if isinf(s)
    r = s;
else
    r = (s - 1.76) / 6.02;
end
end
