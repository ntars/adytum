function y = erf(x)
% ERF  Error function (Abramowitz & Stegun 7.1.26, |error| < 1.5e-7).
p = 0.3275911;
a1 = 0.254829592;
a2 = -0.284496736;
a3 = 1.421413741;
a4 = -1.453152027;
a5 = 1.061405429;
t = 1 ./ (1 + p .* abs(x));
poly = ((((a5 .* t + a4) .* t + a3) .* t + a2) .* t + a1) .* t;
y = sign(x) .* (1 - poly .* exp(-x .* x));
end
