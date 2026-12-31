function T = otsuthresh(counts)
% OTSUTHRESH  Global Otsu threshold from histogram counts.
% T = otsuthresh(counts) treats counts as N equal-width histogram bins
% spanning [0,1] and returns the normalized split point k/N that maximizes
% the between-class variance of the two thresholded classes.
counts = double(counts(:));
n = numel(counts);
if n < 2
  error('Adytum:InvalidArgument', 'otsuthresh: counts must have at least two bins');
end
if any(counts < 0) || sum(counts) <= 0
  error('Adytum:InvalidArgument', 'otsuthresh: counts must be nonnegative with positive total');
end
total = sum(counts);
p = counts / total;
pos = (1:n)';
mu_t = sum(p .* pos);
omega = 0;
mu = 0;
best = -Inf;
idx = 0;
for k = 1:n-1
  omega = omega + p(k);
  mu = mu + p(k) * k;
  if omega <= 0 || omega >= 1
    continue;
  end
  v = (mu_t * omega - mu)^2 / (omega * (1 - omega));
  if v > best
    best = v;
    idx = k;
  end
end
if idx == 0
  T = 0;
else
  T = idx / n;
end
end
