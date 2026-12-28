function y = nthroot(x, n)
% NTHROOT  Real n-th root (keeps the sign for odd n on negative values).
y = sign(x) .* abs(x) .^ (1 ./ n);
end
