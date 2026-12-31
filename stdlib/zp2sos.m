function [sos, g] = zp2sos(z, p, k)
% ZP2SOS  Convert zeros, poles, and gain to second-order sections.
% [sos,g] = zp2sos(z,p,k) groups conjugate pole/zero pairs into real
% quadratic sections of the form [b0 b1 b2 a0 a1 a2] and returns the
% overall gain g = k. Missing zeros or poles at the origin are padded so
% that the number of zeros and poles is equal.
if nargin < 3 || isempty(k)
  k = 1;
end
z = z(:);
p = p(:);
nz = numel(z);
np = numel(p);
N = max(nz, np);
if nz < N
  z = [z; zeros(N - nz, 1)];
end
if np < N
  p = [p; zeros(N - np, 1)];
end
if N == 0
  sos = [1 0 0 1 0 0];
  g = k;
  return;
end
fz = root_factors(z);
fp = root_factors(p);
L = max(numel(fz), numel(fp));
sos = zeros(L, 6);
for i = 1:L
  if i <= numel(fz)
    br = fz{i};
  else
    br = [1 0 0];
  end
  if i <= numel(fp)
    ar = fp{i};
  else
    ar = [1 0 0];
  end
  br = pad3(br);
  ar = pad3(ar);
  sos(i, :) = [br, ar];
end
g = k;
end

function F = root_factors(r)
r = r(:);
n = numel(r);
used = false(n, 1);
F = {};
reals = [];
tol = 1e-9;
for i = 1:n
  if used(i)
    continue;
  end
  ri = r(i);
  if abs(imag(ri)) > tol * max(1, abs(ri))
    best = 0;
    bd = Inf;
    for j = i+1:n
      if ~used(j)
        dd = abs(r(j) - conj(ri));
        if dd < bd
          bd = dd;
          best = j;
        end
      end
    end
    if best > 0 && bd < 1e-6 * max(1, abs(ri))
      used(i) = true;
      used(best) = true;
      F{end + 1} = [1, -2 * real(ri), abs(ri)^2];
    else
      used(i) = true;
      reals(end + 1) = real(ri);
    end
  else
    used(i) = true;
    reals(end + 1) = real(ri);
  end
end
kk = 1;
while kk + 1 <= numel(reals)
  r1 = reals(kk);
  r2 = reals(kk + 1);
  F{end + 1} = [1, -(r1 + r2), r1 * r2];
  kk = kk + 2;
end
if kk <= numel(reals)
  F{end + 1} = [1, -reals(kk), 0];
end
end

function v = pad3(v)
v = v(:).';
if numel(v) < 3
  v = [v, zeros(1, 3 - numel(v))];
elseif numel(v) > 3
  v = v(1:3);
end
end
