function H = evalfr(sys, s)
% EVALFR  Evaluate a system response at complex frequency point(s).
% H = evalfr(sys,s) evaluates the transfer function or state-space
% descriptor at s (rad/s), returning H = G(s). Supported descriptors are
% tf, zpk, and ss (SISO).
if ~(isstruct(sys) && isfield(sys, 'Type'))
  error('Adytum:InvalidArgument', 'evalfr: expected a system descriptor');
end
sz = size(s);
sv = s(:);
H = zeros(numel(sv), 1);
tp = sys.Type;
for k = 1:numel(sv)
  sk = sv(k);
  if strcmp(tp, 'tf')
    H(k) = polyval(sys.Num, sk) / polyval(sys.Den, sk);
  elseif strcmp(tp, 'zpk')
    num = sys.K;
    for j = 1:numel(sys.Z)
      num = num * (sk - sys.Z(j));
    end
    den = 1;
    for j = 1:numel(sys.P)
      den = den * (sk - sys.P(j));
    end
    H(k) = num / den;
  elseif strcmp(tp, 'ss')
    A = sys.A; B = sys.B; C = sys.C; D = sys.D;
    n = size(A, 1);
    H(k) = C(1, :) * ((sk * eye(n) - A) \ B(:, 1)) + D(1, 1);
  else
    error('Adytum:InvalidArgument', 'evalfr: unknown system type');
  end
end
H = reshape(H, sz);
end
