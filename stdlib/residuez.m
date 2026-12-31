function [r, p, k] = residuez(b, a)
% RESIDUEZ  Partial fraction expansion of a rational function in z^-1.
% [r,p,k] = residuez(b,a) expands B(z)/A(z), with
%   B(z) = b(1) + b(2)z^-1 + ... and A(z) = a(1) + a(2)z^-1 + ...,
% as sum_i r(i)/(1 - p(i)z^-1) plus direct terms
% k(1) + k(2)z^-1 + ... . Repeated poles are supported via a linear
% system in the coefficients of the partial fractions.
if nargin < 2
  error('Adytum:InvalidArgument', 'residuez: requires numerator and denominator');
end
b = b(:).';
a = a(:).';
if numel(a) < 1 || all(a == 0)
  error('Adytum:InvalidArgument', 'residuez: denominator must be nonzero');
end
n = numel(a) - 1;
m = numel(b) - 1;
if n == 0
  r = [];
  p = [];
  k = b / a(1);
  return;
end
% Strip leading zeros from the denominator polynomial in z.
poles = roots(a);
% Group numerically equal poles to detect multiplicities.
tol = 1e-6;
used = false(1, n);
groups = {};
for i = 1:n
  if used(i)
    continue;
  end
  idx = find(abs(poles - poles(i)) <= tol * max(1, abs(poles(i))));
  used(idx) = true;
  groups{end + 1} = poles(idx);
end
% Build the partial-fraction basis and solve for all residues and
% direct-term coefficients at once.
if m >= n
  d = m - n;
else
  d = -1;
end
Mr = max(m, n - 1) + 1;
cols = {};
pvec = [];
for gi = 1:numel(groups)
  grp = groups{gi};
  mult = numel(grp);
  pcore = mean(grp);
  % Divide A(x) by (1 - pcore*x)^mult where x = z^-1.
  base = a;
  for t = 1:mult
    base = poly_div_linear_asc(base, pcore);
  end
  for j = 1:mult
    term = base;
    for t = 1:(mult - j)
      term = conv(term, [1, -pcore]);
    end
    cols{end + 1} = term;
    pvec(end + 1, 1) = [pcore];
  end
end
if d >= 0
  for l = 0:d
    cols{end + 1} = [zeros(1, l), a];
  end
end
ncol = numel(cols);
M = zeros(Mr, ncol);
for j = 1:ncol
  c = cols{j};
  M(1:numel(c), j) = c(:);
end
rhs = zeros(Mr, 1);
rhs(1:numel(b)) = b(:);
sol = M \ rhs;
r = reshape(sol(1:n), [], 1);
pvec = reshape(pvec, [], 1);
if max(abs(imag(pvec))) < 1e-12 && max(abs(imag(r))) < 1e-12
  pvec = real(pvec);
  r = real(r);
end
p = pvec;
if d >= 0
  k = reshape(sol(n + 1:end), 1, []);
  if max(abs(imag(k))) < 1e-12
    k = real(k);
  end
else
  k = [];
end
end

function q = poly_div_linear_asc(c, p)
% Divide ascending coefficient list c(x) by (1 - p*x). Exact division.
c = c(:).';
L = numel(c) - 1;
if L < 1
  q = 0;
  return;
end
q = zeros(1, L);
q(1) = c(1);
for k = 2:L
  q(k) = c(k) + p * q(k - 1);
end
end
