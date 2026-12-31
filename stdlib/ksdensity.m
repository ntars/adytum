function [f, xi] = ksdensity(y, varargin)
% KSDENSITY  Kernel smoothing density estimate (Gaussian kernel).
% [f,xi] = ksdensity(y) evaluates a Gaussian kernel density estimate of
% sample y at 100 equally spaced points spanning min(y) to max(y), using
% the normal-rule bandwidth h = (4/(3*n))^(1/5)*std(y).
% [f,xi] = ksdensity(y, xi) evaluates at the supplied points.
% Name-value options: 'Bandwidth' (positive scalar), 'Kernel' ('normal'),
% 'Function' ('pdf').
y = y(:);
n = numel(y);
if n == 0
  error('Adytum:InvalidArgument', 'ksdensity: sample must be nonempty');
end
h = (4 / (3 * n))^(1 / 5) * std(y);
if h <= 0
  h = 1e-12 * max(1, abs(y(1)));
end
xi_given = false;
xi = [];
k = 1;
if ~isempty(varargin) && isnumeric(varargin{1})
  xi = varargin{1};
  xi_given = true;
  k = 2;
end
while k <= numel(varargin)
  if k + 1 > numel(varargin)
    error('Adytum:InvalidArgument', 'ksdensity: missing option value');
  end
  name = lower(char(varargin{k}));
  val = varargin{k + 1};
  if strcmp(name, 'bandwidth')
    h = val;
    if h <= 0
      error('Adytum:InvalidArgument', 'ksdensity: bandwidth must be positive');
    end
  elseif strcmp(name, 'kernel')
    kern = lower(char(val));
    if ~strcmp(kern, 'normal')
      error('Adytum:InvalidArgument', 'ksdensity: only the normal kernel is supported');
    end
  elseif strcmp(name, 'function')
    fn = lower(char(val));
    if ~strcmp(fn, 'pdf')
      error('Adytum:InvalidArgument', 'ksdensity: only the pdf function is supported');
    end
  elseif strcmp(name, 'points')
    xi = val;
    xi_given = true;
  else
    error('Adytum:InvalidArgument', 'ksdensity: unknown option');
  end
  k = k + 2;
end
if ~xi_given || isempty(xi)
  xi = linspace(min(y), max(y), 100).';
  sz = size(xi);
else
  sz = size(xi);
  xi = xi(:);
end
m = numel(xi);
f = zeros(m, 1);
c = 1 / (n * h * sqrt(2 * pi));
for j = 1:m
  q = xi(j);
  s = 0;
  for i = 1:n
    s = s + exp(-0.5 * ((q - y(i)) / h)^2);
  end
  f(j) = c * s;
end
f = reshape(f, sz);
xi = reshape(xi, sz);
end
