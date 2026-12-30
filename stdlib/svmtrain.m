function model = svmtrain(X, Y, lambda)
% SVMTRAIN  Linear SVM trained by subgradient descent on the hinge loss.
if nargin < 3
  lambda = 0.01;
end
[n, d] = size(X);
Y = Y(:);
w = zeros(d, 1);
b = 0;
for epoch = 1:2000
  eta = 1 / (1 + lambda * epoch);
  for i = 1:n
    margin = Y(i) * (X(i, :) * w + b);
    if margin < 1
      w = w - eta * (lambda * w - Y(i) * X(i, :)');
      b = b + eta * Y(i);
    else
      w = w - eta * lambda * w;
    end
  end
end
model = struct('w', w, 'b', b, 'lambda', lambda);
end
