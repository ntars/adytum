function r = frnd(d1, d2)
% FRND  F-distribution random numbers.
x = chi2rnd(d1) / d1;
y = chi2rnd(d2) / d2;
r = x / y;
end
