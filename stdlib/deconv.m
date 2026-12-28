function [q, r] = deconv(u, v)
% DECONV  Polynomial division: u = conv(v, q) + r.
u = u(:).';
v = v(:).';
nv = numel(v);
if nv == 0 || v(1) == 0
    error('Adytum:InvalidArgument', 'deconv: leading coefficient of v must be nonzero');
end
nu = numel(u);
nq = max(nu - nv + 1, 0);
q = zeros(1, nq);
r = u;
for k = 1:nq
    qk = r(k) / v(1);
    q(k) = qk;
    r(k:k + nv - 1) = r(k:k + nv - 1) - qk * v;
end
end
