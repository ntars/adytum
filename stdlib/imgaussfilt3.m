function B = imgaussfilt3(A, sigma)
% IMGAUSSFILT3  3-D Gaussian smoothing filter (separable, replicate border).
% B = IMGAUSSFILT3(A,SIGMA) smooths numeric 3-D array A with a separable
% Gaussian kernel whose per-axis standard deviations are SIGMA (a positive
% scalar or 1-by-3 vector). The 1-D kernels are Gaussian weights
% exp(-t^2/(2*sigma_d^2)) truncated at |t| <= ceil(3*sigma_d) and
% normalized to sum 1; borders replicate the nearest sample so constant
% volumes are preserved. A 2-D input is treated as one slice. The result
% is double with the same size as A.
if nargin < 2
  error('Adytum:InvalidArgument', 'imgaussfilt3: requires A and sigma');
end
if ~isnumeric(sigma) || ~isreal(sigma) || numel(sigma) > 3
  error('Adytum:InvalidArgument', 'imgaussfilt3: sigma must be a positive scalar or 3-vector');
end
if numel(sigma) == 1
  sigma = [sigma sigma sigma];
elseif numel(sigma) == 2
  sigma = [sigma(1) sigma(2) sigma(2)];
end
for d = 1:3
  if ~isfinite(sigma(d)) || sigma(d) <= 0
    error('Adytum:InvalidArgument', 'imgaussfilt3: sigma values must be positive finite');
  end
end
if ~isnumeric(A) && ~islogical(A)
  error('Adytum:InvalidArgument', 'imgaussfilt3: input must be numeric or logical');
end
sa = size(A);
if numel(sa) < 3
  sa(3) = 1;
end
if numel(sa) > 3
  error('Adytum:InvalidArgument', 'imgaussfilt3: input must be 2-D or 3-D');
end
A3 = reshape(double(A), sa(1), sa(2), sa(3));
r1 = max(1, ceil(3 * sigma(1)));
r2 = max(1, ceil(3 * sigma(2)));
r3 = max(1, ceil(3 * sigma(3)));
w1 = zeros(1, 2 * r1 + 1);
w2 = zeros(1, 2 * r2 + 1);
w3 = zeros(1, 2 * r3 + 1);
for t = -r1:r1
  w1(t + r1 + 1) = exp(-t^2 / (2 * sigma(1)^2));
end
for t = -r2:r2
  w2(t + r2 + 1) = exp(-t^2 / (2 * sigma(2)^2));
end
for t = -r3:r3
  w3(t + r3 + 1) = exp(-t^2 / (2 * sigma(3)^2));
end
w1 = w1 / sum(w1);
w2 = w2 / sum(w2);
w3 = w3 / sum(w3);
m = sa(1);
n = sa(2);
p = sa(3);
tmp1 = zeros(m, n, p);
for i = 1:m
  for j = 1:n
    for k = 1:p
      s = 0;
      for t = -r1:r1
        ii = i + t;
        if ii < 1
          ii = 1;
        elseif ii > m
          ii = m;
        end
        s = s + w1(t + r1 + 1) * A3(ii, j, k);
      end
      tmp1(i, j, k) = s;
    end
  end
end
tmp2 = zeros(m, n, p);
for i = 1:m
  for j = 1:n
    for k = 1:p
      s = 0;
      for t = -r2:r2
        jj = j + t;
        if jj < 1
          jj = 1;
        elseif jj > n
          jj = n;
        end
        s = s + w2(t + r2 + 1) * tmp1(i, jj, k);
      end
      tmp2(i, j, k) = s;
    end
  end
end
B = zeros(m, n, p);
for i = 1:m
  for j = 1:n
    for k = 1:p
      s = 0;
      for t = -r3:r3
        kk = k + t;
        if kk < 1
          kk = 1;
        elseif kk > p
          kk = p;
        end
        s = s + w3(t + r3 + 1) * tmp2(i, j, kk);
      end
      B(i, j, k) = s;
    end
  end
end
B = reshape(B, size(A));
end
