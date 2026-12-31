% makedist, pdf, cdf, icdf (analytic).
d1 = makedist('Normal', 2, 3);
ok1 = abs(pdf(d1, 2) - 1 / (3 * sqrt(2 * pi))) < 1e-12;
ok2 = abs(cdf(d1, 2) - 0.5) < 1e-12;
ok3 = abs(icdf(d1, 0.5) - 2) < 1e-12;
pr = [0.1 0.5 0.9];
ok4 = max(abs(cdf(d1, icdf(d1, pr)) - pr)) < 1e-10;
ok5 = isequal(size(cdf(d1, [1 2 3])), [1 3]) && isequal(size(icdf(d1, [0.1 0.5 0.9])), [1 3]);
d1b = makedist('normal', 'mean', 2, 'std', 3);
ok6 = strcmp(d1b.Type, 'Normal') && d1b.mu == 2 && d1b.sigma == 3;

d2 = makedist('Uniform', 0, 2);
ok7 = max(abs(pdf(d2, [0.5 1 1.5]) - 0.5)) < 1e-12;
ok8 = abs(cdf(d2, 1) - 0.5) < 1e-12 && abs(icdf(d2, 0.25) - 0.5) < 1e-12;
ok9 = pdf(d2, 3) == 0 && cdf(d2, -1) == 0 && cdf(d2, 3) == 1;
d2b = makedist('Uniform', 'Lower', -1, 'Upper', 1);
ok10 = d2b.a == -1 && d2b.b == 1;

d3 = makedist('Exponential', 2);
ok11 = abs(pdf(d3, 0) - 0.5) < 1e-12 && abs(cdf(d3, 2) - (1 - exp(-1))) < 1e-12;
ok12 = abs(icdf(d3, 1 - exp(-1)) - 2) < 1e-12;

d4 = makedist('Gamma', 1, 2);
ok13 = abs(cdf(d4, 2) - (1 - exp(-1))) < 1e-12 && abs(icdf(d4, 1 - exp(-1)) - 2) < 1e-9;
d5 = makedist('Beta', 1, 1);
ok14 = abs(pdf(d5, 0.3) - 1) < 1e-12 && abs(cdf(d5, 0.3) - 0.3) < 1e-12 && abs(icdf(d5, 0.3) - 0.3) < 1e-12;
d6 = makedist('Weibull', 2, 1);
ok15 = abs(cdf(d6, 2) - (1 - exp(-1))) < 1e-12 && abs(icdf(d6, 0.5) - 2 * log(2)) < 1e-12;

d7 = makedist('Rayleigh', 2);
ok16 = abs(cdf(d7, 2) - (1 - exp(-0.5))) < 1e-12 && abs(icdf(d7, cdf(d7, 2)) - 2) < 1e-10;
d8 = makedist('ChiSquare', 2);
ok17 = abs(cdf(d8, 2) - (1 - exp(-1))) < 1e-10 && abs(pdf(d8, 2) - 0.5 * exp(-1)) < 1e-10;
d9 = makedist('t', 1);
ok18 = abs(cdf(d9, 0) - 0.5) < 1e-12 && abs(pdf(d9, 0) - 1 / pi) < 1e-12 && abs(cdf(d9, 1) - 0.75) < 1e-8;
d10 = makedist('F', 2, 2);
ok17 = abs(cdf(d10, 1) - 0.5) < 1e-10 && abs(icdf(d10, 0.5) - 1) < 1e-8;

d11 = makedist('Lognormal', 0, 1);
ok18 = abs(cdf(d11, 1) - 0.5) < 1e-12 && abs(pdf(d11, 1) - 1 / sqrt(2 * pi)) < 1e-12 && abs(icdf(d11, 0.5) - 1) < 1e-12;
d12 = makedist('Poisson', 2);
ok17 = abs(pdf(d12, 0) - exp(-2)) < 1e-12 && abs(pdf(d12, 2) - 2 * exp(-2)) < 1e-12 && icdf(d12, 0.5) == 2;
d13 = makedist('binom', 4, 0.5);
ok18 = abs(pdf(d13, 2) - 0.375) < 1e-12 && abs(cdf(d13, 1) - 0.3125) < 1e-12 && icdf(d13, 0.5) == 2;
d14 = makedist('Geometric', 0.25);
ok17 = abs(pdf(d14, 1) - 0.25) < 1e-12 && abs(pdf(d14, 2) - 0.1875) < 1e-12 && icdf(d14, 0.5) == 3;
d15 = makedist('NegativeBinomial', 2, 0.5);
ok18 = abs(pdf(d15, 3) - nbinpdf(3, 2, 0.5)) < 1e-12 && icdf(d15, 0.4) == nbininv(0.4, 2, 0.5);
d16 = makedist('DiscreteUniform', 6);
ok17 = abs(pdf(d16, 3) - 1 / 6) < 1e-12 && abs(cdf(d16, 3) - 0.5) < 1e-12 && icdf(d16, 0.5) == 3;

ok18 = abs(pdf('Normal', 0, 0, 1) - normpdf(0)) < 1e-12 && abs(cdf('Exponential', 1, 1) - (1 - exp(-1))) < 1e-12 && abs(icdf('Uniform', 0.25, 0, 2) - 0.5) < 1e-12;
nanv = icdf(d2, [-0.1 1.1]);
ok17 = all(isnan(nanv));
ok18 = false;
try
  makedist('Normal', 0, -1);
catch
  ok18 = true;
end
ok17 = false;
try
  makedist('Bogus');
catch
  ok17 = true;
end
ok18 = false;
try
  makedist('Normal', 'bogus', 1);
catch
  ok18 = true;
end
ok17 = false;
try
  makedist('Uniform', 1, 1);
catch
  ok17 = true;
end
ok18 = false;
try
  makedist('Binomial', 3, 1.5);
catch
  ok18 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok17 ok18 ok17 ok18 ok17 ok18 ok17 ok18 ok17 ok18 ok17 ok18 ok17 ok18]);
