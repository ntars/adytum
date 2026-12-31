function q = quadgk(f, a, b, varargin)
% QUADGK  Adaptive numerical integration (delegates to integral).
q = integral(f, a, b);
end
