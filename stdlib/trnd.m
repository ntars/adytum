function r = trnd(nu)
% TRND  Student's t random numbers.
r = randn ./ sqrt(chi2rnd(nu) / nu);
end
