function q = quad2d(fun, a, b, c, d, varargin)
% QUAD2D  Numerically integrate f(x,y) over a <= x <= b, c <= y <= d.
q = integral2(fun, a, b, c, d);
end
