function [sn, cn, dn] = ellipj(u, m, tol)
% ELLIPJ  Jacobi elliptic functions sn, cn, dn for parameter m.
if nargin < 3 || isempty(tol), tol = 1e-14; end
if m < 0 || m > 1
    error('Adytum:InvalidArgument', 'ellipj: m must be in [0,1]');
end
sn = zeros(size(u)); cn = zeros(size(u)); dn = zeros(size(u));
for k = 1:numel(u)
    uu = u(k);
    if m == 0
        sn(k) = sin(uu); cn(k) = cos(uu); dn(k) = 1;
        continue;
    elseif m == 1
        sn(k) = tanh(uu); cn(k) = 1 / cosh(uu); dn(k) = cn(k);
        continue;
    end
    A = zeros(1, 64); C = zeros(1, 64);
    A(1) = 1; B = sqrt(1 - m); C(1) = sqrt(m);
    n = 1;
    while C(n) > tol && n < 60
        A(n + 1) = 0.5 * (A(n) + B);
        B = sqrt(A(n) * B);
        C(n + 1) = 0.5 * (A(n) - B);
        n = n + 1;
    end
    phi = 2^n * A(n) * uu;
    for i = n:-1:1
        phi = 0.5 * (phi + asin(C(i) / A(i) * sin(phi)));
    end
    sn(k) = sin(phi);
    cn(k) = cos(phi);
    dn(k) = sqrt(1 - m * sn(k)^2);
end
end
