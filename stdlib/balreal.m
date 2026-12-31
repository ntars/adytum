function [sysb, g, T, Ti] = balreal(sys)
% BALREAL  Balanced realization of a continuous state-space system.
% [sysb,g,T,Ti] = balreal(sys) computes the controllability and
% observability Gramians Wc, Wo, Cholesky factors Wc = R*R' and
% Wo = L*L', and SVD L'*R = U*diag(g)*V'. The balancing transformation
% T = R*V*diag(g^(-1/2)) yields a realization with equal diagonal
% controllability and observability Gramians diag(g).
[A, B, C, D] = local_ss(sys);
Wc = gram(ss(A, B, C, D), 'c');
Wo = gram(ss(A, B, C, D), 'o');
Wc = (Wc + Wc') / 2;
Wo = (Wo + Wo') / 2;
R = chol(Wc, 'lower');
L = chol(Wo, 'lower');
[U, S, V] = svd(L' * R);
g = reshape(diag(S), [], 1);
sq = sqrt(g);
T = R * V * diag(1 ./ sq);
Ti = diag(1 ./ sq) * U' * L';
Ab = Ti * A * T;
Bb = Ti * B;
Cb = C * T;
Db = D;
sysb = ss(Ab, Bb, Cb, Db);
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
error('Adytum:InvalidArgument', 'balreal: unsupported system descriptor');
end
