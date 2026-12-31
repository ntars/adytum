function [up, lo] = envelope(x)
% ENVELOPE  Signal envelope via analytic signal magnitude.
x = x(:);
h = hilbert(x);
up = abs(h);
if nargout > 1
    lo = -up;
end
end
