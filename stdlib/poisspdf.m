function y = poisspdf(k, lam)
% POISSPDF  Poisson probability mass function.
y = exp(-lam) .* lam .^ k ./ gamma(k + 1);
end
