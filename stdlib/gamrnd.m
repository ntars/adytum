function r = gamrnd(a, b)
% GAMRND  Gamma random numbers (integer shape via a sum of exponentials).
if nargin < 2
  b = 1;
end
r = zeros(size(a));
for i = 1:numel(a)
  s = 0;
  for k = 1:a(i)
    s = s + exprnd(1);
  end
  r(i) = s * b;
end
end
