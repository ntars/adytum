function gmm = fitgmdist(X, k)
% FITGMDIST  Gaussian mixture model via EM (diagonal covariance).
[n, d] = size(X);
mu = X(1:k, :);
var = ones(k, d);
w = ones(1, k) / k;
for iter = 1:100
  R = zeros(n, k);
  for i = 1:n
    for j = 1:k
      p = w(j);
      for c = 1:d
        p = p * exp(-0.5 * (X(i, c) - mu(j, c))^2 / var(j, c)) / sqrt(2 * pi * var(j, c));
      end
      R(i, j) = p;
    end
    R(i, :) = R(i, :) / (sum(R(i, :)) + 1e-300);
  end
  nk = sum(R, 1);
  for j = 1:k
    w(j) = nk(j) / n;
    if nk(j) > 0
      for c = 1:d
        mu(j, c) = sum(R(:, j) .* X(:, c)) / nk(j);
        var(j, c) = sum(R(:, j) .* (X(:, c) - mu(j, c)) .^ 2) / nk(j) + 1e-9;
      end
    end
  end
end
gmm = struct('mu', mu, 'var', var, 'w', w);
end
