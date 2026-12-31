function x = waverec(c, l, wname)
% WAVEREC  Reconstruct a 1-D signal from a multi-level Haar decomposition.
%   X = waverec(C, L) reconstructs the row-vector signal from wavelet
%   decomposition coefficients C and bookkeeping vector L produced by
%   wavedec. L has the form [len(A_N), len(D_N), ..., len(D_1)] and
%   sum(L) must equal numel(C). The optional WNAME argument accepts 'haar'.
if nargin < 2
    error('Adytum:InvalidArgument', 'waverec: C and L are required');
end
if nargin >= 3 && ~isempty(wname)
    if isstring(wname), wname = char(wname); end
    if ~ischar(wname)
        error('Adytum:InvalidArgument', 'waverec: wname must be a character vector');
    end
end
c = double(c(:))';
l = double(l(:))';
if isempty(c) || isempty(l)
    error('Adytum:InvalidArgument', 'waverec: C and L must be nonempty');
end
if any(~isfinite(l)) || any(l < 1) || any(floor(l) ~= l)
    error('Adytum:InvalidArgument', 'waverec: L entries must be positive integers');
end
if sum(l) ~= numel(c)
    error('Adytum:InvalidArgument', 'waverec: sum(L) must equal numel(C)');
end
A = c(1:l(1));
idx = l(1);
for k = 2:numel(l)
    D = c(idx + 1:idx + l(k));
    idx = idx + l(k);
    if numel(A) ~= numel(D)
        error('Adytum:InvalidArgument', 'waverec: L bookkeeping is inconsistent');
    end
    n = numel(A);
    y = zeros(1, 2 * n);
    y(1:2:end) = (A + D) / sqrt(2);
    y(2:2:end) = (A - D) / sqrt(2);
    A = y;
end
x = A;
end
