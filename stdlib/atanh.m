function y = atanh(x)
% ATANH  Inverse hyperbolic tangent (complex-capable, elementwise).
y = 0.5 * log((1 + x) ./ (1 - x));
end
