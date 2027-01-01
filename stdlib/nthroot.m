function y = nthroot(x, n)
% NTHROOT  Real n-th root (keeps the sign for odd n on negative values).
if n == 0
    error('Adytum:InvalidArgument', 'nthroot: N must be nonzero');
end
if any(x(:) < 0) && (mod(n, 2) == 0 || n ~= round(n))
    error('Adytum:InvalidArgument', 'nthroot: N must be an odd integer when X is negative');
end
y = sign(x) .* abs(x) .^ (1 ./ n);
end
