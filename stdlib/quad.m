function q = quad(fun, a, b, tol)
% QUAD  Adaptive numerical integration of fun over [a, b].
%   Delegates to integral (adaptive Simpson).
    if nargin < 3
        error('Adytum:InvalidArgument', 'quad: expected (fun, a, b)');
    end
    q = integral(fun, a, b);
end
