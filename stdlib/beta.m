function y = beta(a, b)
% BETA  Beta function: gamma(a) * gamma(b) / gamma(a + b).
y = gamma(a) .* gamma(b) ./ gamma(a + b);
end
