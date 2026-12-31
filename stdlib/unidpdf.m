function y = unidpdf(x, n)
% UNIDPDF  Discrete uniform probability density on 1..n.
y = zeros(size(x));
ok = x >= 1 & x <= n & x == fix(x);
y(ok) = 1 / n;
end
