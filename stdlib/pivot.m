function W = pivot(S, var, data, varargin)
% PIVOT  Synonym wrapper for unstack (legacy name).
%   W = pivot(S, var, data, ...) calls unstack(S, var, data, ...).
    if nargin < 3
        error('Adytum:InvalidArgument', 'pivot: expected (T, var, data)');
    end
    W = unstack(S, var, data, varargin{:});
end
