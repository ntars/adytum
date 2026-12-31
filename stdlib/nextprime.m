function p = nextprime(n)
% NEXTPRIME  Smallest prime strictly greater than n.
% p = nextprime(n) works elementwise and preserves the size of n. All
% values n < 2 map to 2.
if nargin < 1
  error('Adytum:InvalidArgument', 'nextprime: requires an input');
end
if ~isnumeric(n) || any(~isreal(n))
  error('Adytum:InvalidArgument', 'nextprime: input must be real numeric');
end
p = zeros(size(n));
for i = 1:numel(n)
  x = n(i);
  if x < 2
    p(i) = 2;
  else
    c = floor(x) + 1;
    if c <= 2
      c = 2;
    elseif mod(c, 2) == 0
      c = c + 1;
    end
    while ~is_prime(c)
      c = c + 2;
    end
    p(i) = c;
  end
end
end

function tf = is_prime(x)
if x < 2
  tf = false;
  return;
end
if x == 2
  tf = true;
  return;
end
if mod(x, 2) == 0
  tf = false;
  return;
end
d = 3;
tf = true;
while d * d <= x
  if mod(x, d) == 0
    tf = false;
    return;
  end
  d = d + 2;
end
end
