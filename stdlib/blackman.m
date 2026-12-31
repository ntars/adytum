function w = blackman(n, sflag)
% BLACKMAN  Blackman window.
if nargin < 2, sflag = 'symmetric'; end
if n == 1
    w = 1;
    return;
end
if strcmpi(sflag, 'periodic')
    k = (0:n-1)' / n;
else
    k = (0:n-1)' / (n - 1);
end
w = 0.42 - 0.5 * cos(2*pi*k) + 0.08 * cos(4*pi*k);
end
