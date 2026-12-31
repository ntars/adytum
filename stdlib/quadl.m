function q = quadl(fun, a, b)
% QUADL  Adaptive quadrature (delegates to integral).
q = integral(fun, a, b);
end
