function out = imnoise(img, type, a, b)
% IMNOISE  Add noise: 'gaussian' (mean a, variance b) or 'uniform'.
if nargin < 2
  type = 'gaussian';
end
if nargin < 3
  a = 0;
end
if nargin < 4
  b = 0.01;
end
if strcmpi(type, 'uniform')
  out = img + (rand(size(img)) - 0.5) * 0.1;
else
  out = img + a + sqrt(b) * randn(size(img));
end
end
