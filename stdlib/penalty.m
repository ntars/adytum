function q = penalty(x, A, b)
% PENALTY  Sum of squared constraint violations max(0, A*x - b)^2.
if nargin < 3 || isempty(A)
  q = 0;
  return;
end
v = A * x(:) - b(:);
q = sum(max(0, v) .^ 2);
end
