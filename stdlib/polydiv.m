function [q, r] = polydiv(b, a)
% POLYDIV  Divide polynomials in descending powers.
% [Q,R] = POLYDIV(B,A) divides numerator B by nonzero denominator A and
% returns quotient Q and remainder R with B = A*Q + R, where the degree of
% R is smaller than the degree of A. Leading zero coefficients are removed
% from A, B, Q, and R, and the zero polynomial is represented by scalar 0.
if nargin ~= 2
  error('Adytum:InvalidArgument', 'polydiv: requires numerator and denominator');
end
if isempty(a) || isempty(b)
  error('Adytum:InvalidArgument', 'polydiv: polynomial vectors must be nonempty');
end
if ~isvector(a) || ~isvector(b) || ~isnumeric(a) || ~isnumeric(b)
  error('Adytum:InvalidArgument', 'polydiv: inputs must be numeric vectors');
end
b = double(b(:).');
a = double(a(:).');
while numel(a) > 1 && a(1) == 0
  a = a(2:end);
end
if all(a == 0)
  error('Adytum:InvalidArgument', 'polydiv: division by zero polynomial');
end
while numel(b) > 1 && b(1) == 0
  b = b(2:end);
end
if all(b == 0)
  q = 0;
  r = 0;
  return;
end
[q, r] = deconv(b, a);
while numel(q) > 1 && q(1) == 0
  q = q(2:end);
end
while numel(r) > 1 && r(1) == 0
  r = r(2:end);
end
end
