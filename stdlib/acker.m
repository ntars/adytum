function K = acker(A, B, p)
% ACKER  Pole placement for SISO systems (Ackermann's formula).
n = size(A, 1);
C = ctrb(A, B);
if size(C, 1) ~= n || size(C, 2) < n
    error('Adytum:InvalidArgument', 'acker: system must be controllable SISO');
end
C = C(:, 1:n);
phi = poly(p(:).');
M = zeros(n, n);
acc = zeros(n, n);
for k = 1:n+1
    acc = acc + phi(k) * (A ^ (n + 1 - k));
end
e = zeros(1, n);
e(n) = 1;
K = e * inv(C) * acc;
end
