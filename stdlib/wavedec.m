function [c, l] = wavedec(x, n)
% WAVEDEC  Multi-level Haar wavelet decomposition ([c, l] = wavedec(x, n)).
x = x(:)';
maxlev = floor(log2(numel(x)));
if nargin < 2 || n > maxlev
  n = maxlev;
end
A = x;
details = {};
for k = 1:n
  avg = (A(1:2:end) + A(2:2:end)) / sqrt(2);
  det = (A(1:2:end) - A(2:2:end)) / sqrt(2);
  details{end + 1} = det;
  A = avg;
end
c = A;
l = numel(A);
for k = numel(details):-1:1
  c = [c details{k}];
  l = [l numel(details{k})];
end
end
