function [y, tout] = lsim(sys, u, t)
% LSIM  Simulate a continuous system response to input samples u at times t.
if isstruct(sys) && isfield(sys, 'Type')
    if strcmp(sys.Type, 'tf')
        [A, B, C, D] = tf2ss(sys.Num, sys.Den);
    elseif strcmp(sys.Type, 'ss')
        A = sys.A; B = sys.B; C = sys.C; D = sys.D;
    elseif strcmp(sys.Type, 'zpk')
        [n, d] = zp2tf(sys.Z, sys.P, sys.K);
        [A, B, C, D] = tf2ss(n, d);
    else
        error('Adytum:InvalidArgument', 'lsim: unknown system type');
    end
else
    error('Adytum:InvalidArgument', 'lsim: expected a system descriptor');
end
t = t(:);
u = u(:);
n = size(A, 1);
x = zeros(n, 1);
y = zeros(numel(t), 1);
for k = 1:numel(t)
    y(k) = C(1, :) * x + D(1, 1) * u(k);
    if k < numel(t)
        dt = t(k + 1) - t(k);
        M = zeros(n + 1, n + 1);
        M(1:n, 1:n) = A;
        M(1:n, n + 1) = B(:, 1);
        E = expm(M * dt);
        x = E(1:n, 1:n) * x + E(1:n, n + 1) * u(k);
    end
end
tout = t;
if nargout == 0
    plot(tout, y);
end
end
