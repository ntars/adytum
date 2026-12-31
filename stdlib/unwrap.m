function y = unwrap(x, tol)
% UNWRAP  Unwrap phase angles by removing jumps greater than tol (default pi).
if nargin < 2
    tol = pi;
end
y = x;
if isempty(x)
    return;
end
% operate column-wise for matrices, row-wise for vectors
if isvector(x)
    v = x(:);
    out = v;
    off = 0;
    for k = 2:numel(v)
        d = v(k) - v(k - 1);
        if d > tol
            off = off - 2 * pi;
        elseif d < -tol
            off = off + 2 * pi;
        end
        out(k) = v(k) + off;
    end
    if isrow(x)
        y = out.';
    else
        y = out;
    end
else
    for c = 1:size(x, 2)
        y(:, c) = unwrap(x(:, c), tol);
    end
end
end
