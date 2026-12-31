function A = appcoef(c, l, wname, N)
% APPCOEF  Extract approximation coefficients from a 1-D Haar decomposition.
%   A = appcoef(C, L, WNAME, N) reconstructs the approximation coefficients
%   at level N from decomposition [C, L] produced by wavedec. N may be 0
%   (the original signal) through numel(L)-1. A = appcoef(C, L, WNAME)
%   uses the maximum decomposition level. A = appcoef(C, L, N) is accepted
%   with WNAME defaulting to 'haar'.
if nargin < 2
    error('Adytum:InvalidArgument', 'appcoef: C and L are required');
end
maxlev = numel(l) - 1;
if nargin == 2
    error('Adytum:InvalidArgument', 'appcoef: level or wname is required');
elseif nargin == 3
    if ischar(wname) || isstring(wname)
        N = maxlev;
    else
        N = wname;
        wname = 'haar';
    end
else
    if isstring(wname), wname = char(wname); end
    if ~ischar(wname)
        error('Adytum:InvalidArgument', 'appcoef: wname must be a character vector');
    end
end
if ~isnumeric(N) || numel(N) ~= 1 || ~isfinite(double(N)) || floor(double(N)) ~= double(N)
    error('Adytum:InvalidArgument', 'appcoef: N must be an integer');
end
N = double(N);
l = double(l(:))';
if isempty(l) || any(~isfinite(l)) || any(l < 1) || any(floor(l) ~= l)
    error('Adytum:InvalidArgument', 'appcoef: L entries must be positive integers');
end
if N < 0 || N > maxlev
    error('Adytum:InvalidArgument', 'appcoef: N must be between 0 and numel(L)-1');
end
c = double(c(:))';
if sum(l) ~= numel(c)
    error('Adytum:InvalidArgument', 'appcoef: sum(L) must equal numel(C)');
end
A = c(1:l(1));
idx = l(1);
steps = maxlev - N;
for step = 1:steps
    D = c(idx + 1:idx + l(step + 1));
    idx = idx + l(step + 1);
    if numel(A) ~= numel(D)
        error('Adytum:InvalidArgument', 'appcoef: L bookkeeping is inconsistent');
    end
    n = numel(A);
    y = zeros(1, 2 * n);
    y(1:2:end) = (A + D) / sqrt(2);
    y(2:2:end) = (A - D) / sqrt(2);
    A = y;
end
end
