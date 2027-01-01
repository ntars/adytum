function sys = append(varargin)
% APPEND  Block-diagonal state-space combination of LTI system descriptors.
%   SYS = APPEND(SYS1, SYS2, ...) converts each tf/ss/zpk descriptor (or
%   numeric static gain) to state space and returns an ss descriptor whose
%   A, B, C and D matrices are block diagonal. Inputs and outputs are
%   concatenated in argument order.
if nargin < 1
    error('Adytum:InvalidArgument', 'append: at least one system is required');
end
blocks = cell(1, nargin);
total_n = 0;
total_m = 0;
total_p = 0;
for k = 1:nargin
    [Ak, Bk, Ck, Dk] = to_ss(varargin{k});
    blocks{k} = struct('A', Ak, 'B', Bk, 'C', Ck, 'D', Dk);
    total_n = total_n + size(Ak, 1);
    total_m = total_m + size(Bk, 2);
    total_p = total_p + size(Ck, 1);
end
A = zeros(total_n, total_n);
B = zeros(total_n, total_m);
C = zeros(total_p, total_n);
D = zeros(total_p, total_m);
i0 = 0;
j0 = 0;
k0 = 0;
for k = 1:nargin
    Ak = blocks{k}.A;
    Bk = blocks{k}.B;
    Ck = blocks{k}.C;
    Dk = blocks{k}.D;
    nk = size(Ak, 1);
    mk = size(Bk, 2);
    pk = size(Ck, 1);
    if nk > 0
        A(i0 + 1:i0 + nk, i0 + 1:i0 + nk) = Ak;
        B(i0 + 1:i0 + nk, j0 + 1:j0 + mk) = Bk;
        C(k0 + 1:k0 + pk, i0 + 1:i0 + nk) = Ck;
    end
    D(k0 + 1:k0 + pk, j0 + 1:j0 + mk) = Dk;
    i0 = i0 + nk;
    j0 = j0 + mk;
    k0 = k0 + pk;
end
sys = struct('Type', 'ss', 'A', A, 'B', B, 'C', C, 'D', D);
end

function [A, B, C, D] = to_ss(s)
if isnumeric(s) || islogical(s)
    D = double(s);
    [p, m] = size(D);
    A = zeros(0, 0);
    B = zeros(0, m);
    C = zeros(p, 0);
    return;
end
if ~isstruct(s) || ~isfield(s, 'Type')
    error('Adytum:InvalidArgument', 'append: arguments must be system descriptors or numeric gains');
end
if strcmp(s.Type, 'ss')
    A = double(s.A);
    B = double(s.B);
    C = double(s.C);
    D = double(s.D);
    if isempty(A)
        A = zeros(0, 0);
        if isempty(B)
            B = zeros(0, size(D, 2));
        end
        if isempty(C)
            C = zeros(size(D, 1), 0);
        end
    end
elseif strcmp(s.Type, 'tf')
    if ~isvector(s.Num) || ~isvector(s.Den)
        error('Adytum:InvalidArgument', 'append: only SISO tf descriptors are supported');
    end
    [A, B, C, D] = tf2ss(s.Num, s.Den);
elseif strcmp(s.Type, 'zpk')
    num = s.K * poly(s.Z);
    den = poly(s.P);
    [A, B, C, D] = tf2ss(num, den);
elseif strcmp(s.Type, 'pid')
    [num, den] = pid_tf(s);
    [A, B, C, D] = tf2ss(num, den);
else
    error('Adytum:InvalidArgument', 'append: unknown system type');
end
end

function [num, den] = pid_tf(c)
if isfield(c, 'Tf') && c.Tf > 0
    tfv = c.Tf;
    num = [(c.Kp * tfv + c.Kd), (c.Kp + c.Ki * tfv), c.Ki];
    den = [tfv, 1, 0];
else
    num = [c.Kd, c.Kp, c.Ki];
    den = [1, 0];
    while numel(num) > 1 && num(1) == 0
        num = num(2:end);
    end
end
end
