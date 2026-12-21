function x = norminv(p, mu, sigma)
% Inverse normal CDF via Newton iteration on normcdf.
if nargin < 3, sigma = 1; end
if nargin < 2, mu = 0; end
x = zeros(size(p));
for k = 1:numel(p)
  target = p(k);
  lo = -10; hi = 10;
  for iter = 1:100
    mid = (lo + hi) / 2;
    if normcdf(mid, 0, 1) < target
      lo = mid;
    else
      hi = mid;
    end
  end
  x(k) = (lo + hi) / 2;
end
x = mu + sigma .* x;
end
