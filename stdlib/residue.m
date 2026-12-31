function [r, p, k] = residue(b, a)
% RESIDUE  Partial fraction expansion of a rational function in s.
% [r,p,k] = residue(b,a) expands B(s)/A(s), with b and a containing
% polynomial coefficients in descending powers of s, as
%   sum_i r(i)/(s - p(i)) + k(1)s^(d) + k(2)s^(d-1) + ... .
% Repeated poles are supported through a linear system in the coefficients
% of the partial-fraction basis.
if nargin < 2
  error('Adytum:InvalidArgument', 'residue: requires numerator and denominator');
end
b = b(:).';
a = a(:).';
if numel(a) < 1 || all(a == 0)
  error('Adytum:InvalidArgument', 'residue: denominator must be nonzero');
end
n = numel(a) - 1;
m = numel(b) - 1;
if n == 0
  r = [];
  p = [];
  k = b / a(1);
  return;
end
poles = roots(a);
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
  pc = mean(grp);
  base = a;
  for t = 1:mult
    base = poly_div_linear_desc(base, pc);
  end
  for j = 1:mult
    term = base;
    for t = 1:(mult - j)
      term = conv(term, [1, -pc]);
    end
    pad = Mr - numel(term);
    if pad > 0
      cols{end + 1} = [zeros(1, pad), term];
    else
      cols{end + 1} = term;
    end
    pvec(end + 1, 1) = pc;
  end
end
if d >= 0
  for l = d:-1:0
    term = [a, zeros(1, l)];
    pad = Mr - numel(term);
    cols{end + 1} = [zeros(1, pad), term];
  end
end
ncol = numel(cols);
M = zeros(Mr, ncol);
for j = 1:ncol
  c = cols{j};
  M(1:numel(c), j) = c(:);
end
rhs = zeros(Mr, 1);
padb = Mr - numel(b);
if padb > 0
  rhs(padb + 1:end) = b(:);
else
  rhs(1:numel(b)) = b(:);
end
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

function q = poly_div_linear_desc(c, p)
% Divide descending coefficient list c(s) by (s - p). Exact division.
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
