function t = withtol(value, tol)
% WITHTOL  Attach a nonnegative tolerance to a numeric value.
%   t = WITHTOL(value) returns a scalar struct with fields Value and
%   Tol, where Tol defaults to 0.
%   t = WITHTOL(value, tol) uses the given tol; it must be a nonnegative
%   numeric scalar.
if nargin < 2, tol = 0; end
if ~isnumeric(tol) || ~isreal(tol) || isscalar(tol) == false || numel(tol) ~= 1 || any(tol < 0) || any(isnan(tol) | isinf(tol))
    error('Adytum:InvalidArgument', 'Tolerance must be a nonnegative real numeric scalar.');
end
t.Value = value;
t.Tol = tol;
end
