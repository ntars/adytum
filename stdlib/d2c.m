function sysc = d2c(sysd, method)
% D2C  Convert discrete tf/ss to continuous (zoh, euler, tustin).
if nargin < 2 || isempty(method), method = 'zoh'; end
if ~(isstruct(sysd) && isfield(sysd, 'Type') && isfield(sysd, 'Ts'))
    error('Adytum:InvalidArgument', 'd2c: descriptor must include sampling time Ts');
end
Ts = sysd.Ts;
is_tf = strcmp(sysd.Type, 'tf');
if is_tf
    [Ad, Bd, Cd, Dd] = tf2ss(sysd.Num, sysd.Den);
elseif strcmp(sysd.Type, 'ss')
    Ad = sysd.A; Bd = sysd.B; Cd = sysd.C; Dd = sysd.D;
else
    error('Adytum:InvalidArgument', 'd2c: unsupported descriptor type');
end
n = size(Ad, 1);
if strcmpi(method, 'zoh')
    A = logm(Ad) / Ts;
    B = A * inv(Ad - eye(n)) * Bd;
    C = Cd; D = Dd;
    if is_tf
        [num, den] = ss2tf(A, B, C, D, 1);
        sysc = tf(num, den);
    else
        sysc = ss(A, B, C, D);
    end
elseif strcmpi(method, 'euler')
    A = (Ad - eye(n)) / Ts;
    B = Bd / Ts;
    C = Cd; D = Dd;
    if is_tf
        [num, den] = ss2tf(A, B, C, D, 1);
        sysc = tf(num, den);
    else
        sysc = ss(A, B, C, D);
    end
elseif strcmpi(method, 'tustin')
    [numd, dend] = ss2tf(Ad, Bd, Cd, Dd, 1);
    d = numel(dend) - 1;
    c = Ts / 2;
    numc = bilin_back(numd, d, c);
    denc = bilin_back(dend, d, c);
    numc = numc / denc(1);
    denc = denc / denc(1);
    while numel(numc) > 1 && abs(numc(end)) < 1e-12
        numc = numc(1:end - 1);
    end
    while numel(denc) > 1 && abs(denc(end)) < 1e-12
        denc = denc(1:end - 1);
    end
    if is_tf
        sysc = tf(numc, denc);
    else
        [A, B, C, D] = tf2ss(numc, denc);
        sysc = ss(A, B, C, D);
    end
else
    error('Adytum:Unsupported', 'd2c: method not implemented');
end
end

function q = bilin_back(p, d, c)
% Substitute z = (1 + s*c)/(1 - s*c), homogenized to degree d.
q = zeros(1, d + 1);
for k = 0:d
    idx = numel(p) - (d - k);
    a = 0;
    if idx >= 1 && idx <= numel(p)
        a = p(idx);
    end
    if a == 0, continue; end
    left = [1];
    for j = 1:(d - k)
        left = conv(left, [1 c]);
    end
    right = [1];
    for j = 1:k
        right = conv(right, [1 -c]);
    end
    q = q + a * conv(left, right);
end
end
