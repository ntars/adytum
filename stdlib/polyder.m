function q = polyder(p)
% Derivative of polynomial p (descending powers).
n = numel(p);
if n <= 1
  q = 0;
  return;
end
q = p(1:n-1) .* (n-1:-1:1);
end
