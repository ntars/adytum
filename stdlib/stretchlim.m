function lim = stretchlim(I, tol)
% STRETCHLIM  Contrast limits for imadjust (percentile clipping).
if nargin < 2 || isempty(tol), tol = 0.01; end
if numel(tol) == 2
    tlo = tol(1); thi = tol(2);
else
    tlo = tol; thi = tol;
end
v = sort(double(I(:)));
n = numel(v);
lo_i = max(1, floor(tlo * n) + 1);
hi_i = min(n, ceil((1 - thi) * n));
lim = [v(lo_i); v(hi_i)];
end
