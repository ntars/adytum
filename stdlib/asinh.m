function y = asinh(x)
% ASINH  Inverse hyperbolic sine (complex-capable, elementwise).
y = log(x + sqrt(x.^2 + 1));
end
