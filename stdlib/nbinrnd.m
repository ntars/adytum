function r = nbinrnd(rr, p)
% NBINRND  Negative binomial random numbers (gamma-Poisson mixture).
lambda = gamrnd(rr, (1 - p) / p);
r = poissrnd(lambda);
end
