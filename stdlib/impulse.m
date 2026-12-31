function [y, t] = impulse(sys, varargin)
% IMPULSE  Impulse response of a continuous tf/ss/zpk system.
if isnumeric(sys)
    if nargin >= 2 && isnumeric(varargin{1})
        sys = tf(sys, varargin{1});
    else
        error('Adytum:InvalidArgument', 'impulse: expected a system descriptor');
    end
end
[A, B, C, D] = local_ss(sys);
n = size(A, 1);
if n == 0
    t = linspace(0, 10, 101)';
    y = zeros(size(t));
    if nargout == 0, plot(t, y); end
    return;
end
p = eig(A);
neg = -real(p);
neg = neg(neg > 1e-9);
if isempty(neg)
    tend = 10;
else
    tend = min(1000, max(2, 10 / min(neg)));
end
t = linspace(0, tend, 201)';
y = zeros(numel(t), 1);
for k = 1:numel(t)
    E = expm(A * t(k));
    y(k) = C(1, :) * E * B(:, 1);
end
if nargout == 0
    plot(t, y);
end
end

function [A, B, C, D] = local_ss(sys)
if isstruct(sys) && isfield(sys, 'Type')
    if strcmp(sys.Type, 'ss')
        A = sys.A; B = sys.B; C = sys.C; D = sys.D; return;
    elseif strcmp(sys.Type, 'tf')
        [A, B, C, D] = tf2ss(sys.Num, sys.Den); return;
    elseif strcmp(sys.Type, 'zpk')
        [n, d] = zp2tf(sys.Z, sys.P, sys.K);
        [A, B, C, D] = tf2ss(n, d); return;
    end
end
error('Adytum:InvalidArgument', 'impulse: unsupported system descriptor');
end
