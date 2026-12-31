function W = gram(sys, type)
% GRAM  Controllability or observability Gramian of a system.
% W = gram(sys,'c') solves A*W + W*A' + B*B' = 0 for the controllability
% Gramian; W = gram(sys,'o') solves A'*W + W*A + C'*C = 0 for the
% observability Gramian. Continuous tf/zpk/ss descriptors are accepted.
if nargin < 2 || isempty(type)
  type = 'c';
end
[A, B, C, D] = local_ss(sys);
key = lower(char(type));
if strcmp(key, 'c') || strcmp(key, 'controllability')
  W = lyap(A, B * B');
elseif strcmp(key, 'o') || strcmp(key, 'observability')
  W = lyap(A', C' * C);
else
  error('Adytum:InvalidArgument', 'gram: type must be c or o');
end
W = (W + W') / 2;
end

function [A, B, C, D] = local_ss(sys)
if isstruct(sys) && isfield(sys, 'Type')
  if strcmp(sys.Type, 'ss')
    A = sys.A; B = sys.B; C = sys.C; D = sys.D;
    return;
  elseif strcmp(sys.Type, 'tf')
    [A, B, C, D] = tf2ss(sys.Num, sys.Den);
    return;
  elseif strcmp(sys.Type, 'zpk')
    [n, d] = zp2tf(sys.Z, sys.P, sys.K);
    [A, B, C, D] = tf2ss(n, d);
    return;
  end
end
error('Adytum:InvalidArgument', 'gram: unsupported system descriptor');
end
