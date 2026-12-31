function W = pivot(S, data, var, varargin)
% PIVOT  Synonym wrapper for unstack (data column first, indicator second).
    if nargin < 3
        error('Adytum:InvalidArgument', 'pivot: expected (T, data, var)');
    end
    W = unstack(S, data, var, varargin{:});
end
