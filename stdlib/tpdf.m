function y = tpdf(x, v)
% TPDF  Student t probability density function.
y = gamma((v + 1) / 2) / (sqrt(v * pi) * gamma(v / 2)) * (1 + x .^ 2 / v) .^ (-(v + 1) / 2);
end
