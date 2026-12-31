function c = polymul(a, b)
% POLYMUL  Multiply two polynomials in descending powers.
% C = POLYMUL(A,B) returns the convolution of coefficient vectors A and B
% as a row vector (scalar, row, and column vectors are accepted).
if nargin ~= 2
  error('Adytum:InvalidArgument', 'polymul: requires two polynomial vectors');
end
if isempty(a) || isempty(b)
  error('Adytum:InvalidArgument', 'polymul: polynomial vectors must be nonempty');
end
if ~isvector(a) || ~isvector(b) || ~isnumeric(a) || ~isnumeric(b)
  error('Adytum:InvalidArgument', 'polymul: inputs must be numeric vectors');
end
a = double(a(:).');
b = double(b(:).');
c = conv(a, b);
end
