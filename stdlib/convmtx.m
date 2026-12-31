function T = convmtx(c, n)
% CONVMTX  Convolution matrix.
% T = convmtx(c,n) returns the Toeplitz convolution matrix for the vector
% c and a second vector of length n, so that conv(c,x) = T*x when c is a
% column vector (T is (m+n-1)-by-n) and x'*T = conv(c,x) when c is a row
% vector (T is n-by-(m+n-1)).
was_row = size(c, 1) == 1 && size(c, 2) > 1;
c = c(:);
m = numel(c);
if nargin < 2
  n = numel(c);
end
if n < 0 || n ~= floor(n)
  error('Adytum:InvalidArgument', 'convmtx: n must be a nonnegative integer');
end
T = zeros(m + n - 1, n);
for j = 1:n
  T(j:j + m - 1, j) = c;
end
if was_row
  T = T.';
end
end
