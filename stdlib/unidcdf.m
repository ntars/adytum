function y = unidcdf(x, n)
% UNIDCDF  Discrete uniform cumulative distribution on 1..n.
y = floor(min(max(x, 0), n)) / n;
end
