function y = detrend(x)
% DETREND  Remove a least-squares linear trend from x (column-wise for matrices).
sz = size(x);
if isvector(x)
    n = numel(x);
    t = (1:n)';
    A = [t, ones(n, 1)];
    coef = A \ x(:);
    r = x(:) - A * coef;
    y = reshape(r, sz);
else
    y = zeros(sz);
    for c = 1:sz(2)
        y(:, c) = detrend(x(:, c));
    end
end
end
