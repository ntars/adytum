function q = quadv(f, a, b, varargin)
% QUADV  Vectorized adaptive numerical integration (delegates to integral).
q = integral(f, a, b);
end
