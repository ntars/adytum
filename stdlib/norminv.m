function x = norminv(p, mu, sigma)
% NORMINV  Inverse normal CDF via erfinv with boundary handling.
if nargin < 3, sigma = 1; end
if nargin < 2, mu = 0; end
x = zeros(size(p));
for k = 1:numel(p)
    t = p(k);
    if isnan(t) || t < 0 || t > 1
        x(k) = NaN;
    elseif t == 0
        x(k) = -Inf;
    elseif t == 1
        x(k) = Inf;
    else
        x(k) = sqrt(2) * erfinv(2 * t - 1);
    end
end
x = mu + sigma .* x;
end
