function q = polyint(p, k)
% Antiderivative of polynomial p with integration constant k (default 0).
if nargin < 2
  k = 0;
end
n = numel(p);
q = [p(:)' ./ (n:-1:1), k];
end
