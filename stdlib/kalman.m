function [kest, L, P] = kalman(sys, Q, R, N)
% KALMAN  Steady-state Kalman estimator design for a state-space plant.
%   [KEST, L, P] = KALMAN(SYS, Q, R, N) designs the steady-state Kalman
%   filter for the ss descriptor SYS with process noise covariance Q,
%   measurement noise covariance R and cross-covariance N (default 0).
%   Scalar Q/R are expanded to the matching identity-scaled matrices.
%
%   Continuous systems solve the filtering Riccati equation
%     A P + P A' - (P C' + N) R^{-1} (C P + N') + Q = 0
%   and use L = (P C' + N) R^{-1}.  If SYS has a positive Ts field the
%   discrete filtering DARE is solved and L = (A P C' + N)(C P C' + R)^{-1}.
%   KEST is an ss descriptor with inputs [u; y] and outputs [yhat; xhat]:
%     xhat' = (A - L C) xhat + [B - L D, L] [u; y]
%     [yhat; xhat] = [C; I] xhat + [D, 0; 0, 0] [u; y]
if nargin < 3
    error('Adytum:InvalidArgument', 'kalman: requires sys, Q and R');
end
if ~(isstruct(sys) && isfield(sys, 'Type')) || ~strcmp(sys.Type, 'ss')
    error('Adytum:InvalidArgument', 'kalman: sys must be an ss descriptor');
end
A = sys.A; B = sys.B; C = sys.C; D = sys.D;
if ~isnumeric(A) || ndims(A) ~= 2 || size(A, 1) ~= size(A, 2)
    error('Adytum:InvalidArgument', 'kalman: A must be a square matrix');
end
n = size(A, 1);
nu = size(B, 2);
ny = size(C, 1);
if size(B, 1) ~= n || size(C, 2) ~= n || size(D, 1) ~= ny || size(D, 2) ~= nu
    error('Adytum:InvalidArgument', 'kalman: inconsistent state-space dimensions');
end
Q = km_cov(Q, n, 'Q');
R = km_cov(R, ny, 'R');
if nargin < 4 || isempty(N)
    N = zeros(n, ny);
else
    if ~isnumeric(N) || ~isreal(N) || any(~isfinite(N(:)))
        error('Adytum:InvalidArgument', 'kalman: N must be a finite real matrix');
    end
    if numel(N) == 1 && n * ny > 1
        N = double(N) * ones(n, ny);
    end
    if ~isequal(size(N), [n ny])
        error('Adytum:DimensionsMismatch', 'kalman: N must be n-by-ny');
    end
    N = double(N);
end
if rcond(R) == 0
    error('Adytum:SingularMatrix', 'kalman: R must be nonsingular');
end
Ri = inv(R);
discrete = false;
if isfield(sys, 'Ts') && isnumeric(sys.Ts) && numel(sys.Ts) == 1 && sys.Ts > 0
    discrete = true;
end
if discrete
    if all(N(:) == 0)
        P = dare(A, C', Q, R);
        S = C * P * C' + R;
        L = A * P * C' * inv(S);
    else
        P = Q;
        L = zeros(n, ny);
        converged = false;
        for it = 1:5000
            S = C * P * C' + R;
            if rcond(S) == 0
                error('Adytum:SingularMatrix', 'kalman: innovation covariance is singular');
            end
            L = (A * P * C' + N) * inv(S);
            Pn = A * P * A' - (A * P * C' + N) * inv(S) * (C * P * A' + N') + Q;
            if norm(Pn - P, 'fro') < 1e-12 * max(1, norm(P, 'fro'))
                P = Pn;
                converged = true;
                break;
            end
            P = Pn;
        end
        if ~converged
            error('Adytum:NumericalFailure', 'kalman: discrete Riccati iteration did not converge');
        end
        S = C * P * C' + R;
        L = (A * P * C' + N) * inv(S);
    end
else
    At = A - N * Ri * C;
    Qeff = Q - N * Ri * N';
    Qeff = (Qeff + Qeff') / 2;
    P = care(At', C', Qeff, R);
    P = (P + P') / 2;
    L = (P * C' + N) * Ri;
end
if any(~isfinite(P(:))) || any(~isfinite(L(:)))
    error('Adytum:NumericalFailure', 'kalman: estimator solution is not finite');
end
Ae = A - L * C;
Be = [B - L * D, L];
Ce = [C; eye(n)];
De = [D, zeros(ny, ny); zeros(n, nu), zeros(n, ny)];
kest = ss(Ae, Be, Ce, De);
end

function M = km_cov(M, dim, name)
if ~isnumeric(M) || ~isreal(M) || isempty(M) || any(~isfinite(M(:)))
    error('Adytum:InvalidArgument', 'kalman: %s must be a finite real matrix', name);
end
if numel(M) == 1
    M = double(M) * eye(dim);
end
if ~isequal(size(M), [dim dim])
    error('Adytum:DimensionsMismatch', 'kalman: %s must be %d-by-%d', name, dim, dim);
end
M = double(M);
end
