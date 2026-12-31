function y = downsample(x, n)
% DOWNSAMPLE  Keep every n-th sample.
x = x(:);
if nargin < 2, n = 2; end
y = x(1:n:end);
if isrow(x)
    y = y.';
end
end
