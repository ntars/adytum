function sysd = c2d(sys, Ts, method)
% C2D  Convert continuous tf/ss to discrete (zoh, tustin, euler).
if nargin < 3 || isempty(method), method = 'zoh'; end
is_tf = true;
if isstruct(sys) && isfield(sys, 'Type')
    if strcmp(sys.Type, 'ss')
        A = sys.A; B = sys.B; C = sys.C; D = sys.D; is_tf = false;
    elseif strcmp(sys.Type, 'tf')
        [A, B, C, D] = tf2ss(sys.Num, sys.Den);
    elseif strcmp(sys.Type, 'zpk')
        [n, d] = zp2tf(sys.Z, sys.P, sys.K);
        [A, B, C, D] = tf2ss(n, d);
    else
        error('Adytum:InvalidArgument', 'c2d: unknown system type');
    end
else
    error('Adytum:InvalidArgument', 'c2d: expected a system descriptor');
end
n = size(A, 1);
if strcmpi(method, 'zoh')
    M = zeros(n + 1, n + 1);
    M(1:n, 1:n) = A;
    M(1:n, n + 1) = B(:, 1);
    E = expm(M * Ts);
    Ad = E(1:n, 1:n);
    Bd = E(1:n, n + 1);
    Cd = C;
    Dd = D;
elseif strcmpi(method, 'euler')
    Ad = eye(n) + A * Ts;
    Bd = B * Ts;
    Cd = C;
    Dd = D;
elseif strcmpi(method, 'tustin')
    [numc, denc] = ss2tf(A, B, C, D, 1);
    d = numel(denc) - 1;
    nump = zeros(1, d + 1); nump(end - numel(numc) + 1:end) = numc;
    denp = zeros(1, d + 1); denp(end - numel(denc) + 1:end) = denc;
    numt = bilintf(numc, d, 2 / Ts);
    dent = bilintf(denc, d, 2 / Ts);
    numt = numt / dent(1);
    dent = dent / dent(1);
    if is_tf
        sysd = tf(numt, dent);
        sysd.Ts = Ts;
        return;
    end
    [Ad, Bd, Cd, Dd] = tf2ss(numt, dent);
else
    error('Adytum:Unsupported', 'c2d: method not implemented');
end
if is_tf
    [num, den] = ss2tf(Ad, Bd, Cd, Dd, 1);
    sysd = tf(num, den);
else
    sysd = ss(Ad, Bd, Cd, Dd);
end
sysd.Ts = Ts;
end

function q = bilintf(p, d, c)
q = zeros(1, d + 1);
for k = 0:d
    a = 0;
    idx = numel(p) - k;
    if idx >= 1
        a = p(idx);
    end
    if a == 0, continue; end
    left = [1];
    for j = 1:k
        left = conv(left, [1 -1]);
    end
    right = [1];
    for j = 1:(d - k)
        right = conv(right, [1 1]);
    end
    q = q + a * (c^k) * conv(left, right);
end
end
