function [Y, e] = cmdscale(D, p)
% CMDSCALE  Classical multidimensional scaling.
% [Y,e] = cmdscale(D) computes the classical MDS embedding Y of the
% symmetric dissimilarity matrix D. The matrix B = -0.5*J*(D.^2)*J is
% eigendecomposed; Y contains coordinates for the positive eigenvalues and
% e returns all eigenvalues sorted in descending order. If p is given, at
% most p coordinate columns are returned.
D = double(D);
[n, m] = size(D);
if n ~= m
  error('Adytum:InvalidArgument', 'cmdscale: D must be square');
end
if any(any(abs(D - D') > 1e-9 * max(1, max(abs(D(:))))))
  error('Adytum:InvalidArgument', 'cmdscale: D must be symmetric');
end
J = eye(n) - ones(n, n) / n;
B = -0.5 * J * (D.^2) * J;
[V, L] = eig(B);
e = reshape(diag(L), [], 1);
[es, idx] = sort(real(e), 'descend');
V = real(V(:, idx));
if nargin >= 2 && ~isempty(p)
  k = max(0, min(n, round(p)));
else
  if max(es) <= 0
    k = 1;
  else
    k = sum(es > 1e-9 * max(es));
  end
end
if k < 1
  Y = zeros(n, 0);
else
  vals = max(es(1:k), 0);
  Y = V(:, 1:k) * diag(sqrt(vals));
end
e = es;
end
