function y = polyval(p, x)
% Evaluates polynomial p (descending powers) at x.
y = zeros(size(x));
for k = 1:numel(p)
  y = y .* x + p(k);
end
end
