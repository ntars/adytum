function [p, S, mu] = polyfit(x, y, n)
% POLYFIT  Least-squares polynomial fit (descending powers).
x = x(:); y = y(:);
m = size(x, 1);
if nargout >= 3
    mu = [mean(x); std(x)];
    if ~(mu(2) > 0)
        mu(2) = 1;
    end
    xf = (x - mu(1)) / mu(2);
else
    xf = x;
end
V = zeros(m, n + 1);
for k = 0:n
    V(:, n - k + 1) = xf .^ k;
end
r = rank(V);
if r < n + 1
    warning('Adytum:RankDeficient', ...
        'polyfit: Rank deficient, rank = %d, tol = %.6g.', r, ...
        max(size(V)) * eps(norm(V)));
    p = (pinv(V) * y)';
else
    p = (V \ y)';
end
if nargout >= 2
    res = y - V * p';
    normr = norm(res);
    df = max(0, m - (n + 1));
    [~, R] = qr(V, 0);
    S = struct('R', R, 'df', df, 'normr', normr);
end
if nargout < 3
    mu = [];
end
end
