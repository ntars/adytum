function c = polyadd(a, b)
% POLYADD  Add two polynomials in descending powers.
% C = POLYADD(A,B) aligns A and B at their constant terms (trailing
% elements) and returns their coefficient sum as a row vector. Scalar,
% row, and column polynomial vectors are accepted; the result is not
% trimmed of leading zeros.
if nargin ~= 2
  error('Adytum:InvalidArgument', 'polyadd: requires two polynomial vectors');
end
if isempty(a) || isempty(b)
  error('Adytum:InvalidArgument', 'polyadd: polynomial vectors must be nonempty');
end
if ~isvector(a) || ~isvector(b) || ~isnumeric(a) || ~isnumeric(b)
  error('Adytum:InvalidArgument', 'polyadd: inputs must be numeric vectors');
end
a = double(a(:).');
b = double(b(:).');
na = numel(a);
nb = numel(b);
n = max(na, nb);
c = zeros(1, n);
oa = n - na;
for k = 1:na
  c(oa + k) = c(oa + k) + a(k);
end
ob = n - nb;
for k = 1:nb
  c(ob + k) = c(ob + k) + b(k);
end
end
