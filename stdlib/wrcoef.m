function y = wrcoef(type, c, l, wname, N)
% WRCOEF  Reconstruct a single approximation or detail branch.
%   Y = wrcoef(TYPE, C, L, WNAME, N) reconstructs the approximation
%   (TYPE = 'a') or detail (TYPE = 'd') branch at level N from the Haar
%   wavelet decomposition [C, L] produced by wavedec. The output has the
%   original signal length. TYPE = 'd' requires N >= 1. The 4-argument
%   form wrcoef(TYPE, C, L, N) defaults WNAME to 'haar'.
if nargin < 4
    error('Adytum:InvalidArgument', 'wrcoef: TYPE, C, L, and level are required');
end
if isstring(type), type = char(type); end
if ~ischar(type) || ~(strcmpi(type, 'a') || strcmpi(type, 'd'))
    error('Adytum:InvalidArgument', 'wrcoef: TYPE must be ''a'' or ''d''');
end
type = lower(type);
if nargin == 4
    N = wname;
    wname = 'haar';
else
    if isstring(wname), wname = char(wname); end
    if ~ischar(wname)
        error('Adytum:InvalidArgument', 'wrcoef: wname must be a character vector');
    end
end
if ~isnumeric(N) || numel(N) ~= 1 || ~isfinite(double(N)) || floor(double(N)) ~= double(N)
    error('Adytum:InvalidArgument', 'wrcoef: N must be an integer');
end
N = double(N);
l = double(l(:))';
if isempty(l) || any(~isfinite(l)) || any(l < 1) || any(floor(l) ~= l)
    error('Adytum:InvalidArgument', 'wrcoef: L entries must be positive integers');
end
c = double(c(:))';
if sum(l) ~= numel(c)
    error('Adytum:InvalidArgument', 'wrcoef: sum(L) must equal numel(C)');
end
maxlev = numel(l) - 1;
if N < 0 || N > maxlev
    error('Adytum:InvalidArgument', 'wrcoef: N must be between 0 and numel(L)-1');
end
if strcmp(type, 'd') && N < 1
    error('Adytum:InvalidArgument', 'wrcoef: detail level N must be at least 1');
end
if strcmp(type, 'a')
    A = c(1:l(1));
    idx = l(1);
    steps = maxlev - N;
    for step = 1:steps
        D = c(idx + 1:idx + l(step + 1));
        idx = idx + l(step + 1);
        if numel(A) ~= numel(D)
            error('Adytum:InvalidArgument', 'wrcoef: L bookkeeping is inconsistent');
        end
        A = inv_step(A, D);
    end
    for step = 1:N
        A = inv_step(A, zeros(1, numel(A)));
    end
    y = A;
else
    seg = maxlev - N + 2;
    offset = sum(l(1:seg - 1)) + 1;
    D = c(offset:offset + l(seg) - 1);
    A = zeros(1, numel(D));
    y = inv_step(A, D);
    for step = 2:N
        y = inv_step(y, zeros(1, numel(y)));
    end
end
end

function out = inv_step(A, D)
n = numel(A);
out = zeros(1, 2 * n);
out(1:2:end) = (A + D) / sqrt(2);
out(2:2:end) = (A - D) / sqrt(2);
end
