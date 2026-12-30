function fplot(fun, interval, varargin)
% FPLOT  Plot a function handle over [a b] with adaptive sampling.
%   FPLOT(fun, [a b]) starts with 33 points and bisects any interval whose
%   midpoint deviates from the linear interpolant by more than 1e-3*yrange
%   (at most 10 refinement rounds), then plots the refined samples.
if nargin < 2 || numel(interval) < 2
  error('Adytum:InvalidCall', 'fplot: expected (fun, [a b])');
end
a = interval(1);
b = interval(2);
xs = linspace(a, b, 33);
ys = zeros(size(xs));
for k = 1:numel(xs)
  ys(k) = fun(xs(k));
end
yrange = max(ys) - min(ys);
if ~(yrange > 0)
  yrange = 1;
end
for round = 1:10
  added = false;
  nx = xs(1);
  ny = ys(1);
  for k = 1:(numel(xs) - 1)
    xm = 0.5 * (xs(k) + xs(k + 1));
    ym = fun(xm);
    lin = 0.5 * (ys(k) + ys(k + 1));
    if abs(ym - lin) > 1e-3 * yrange && abs(xs(k + 1) - xs(k)) > 1e-12
      nx(end + 1) = xm;
      ny(end + 1) = ym;
      added = true;
    end
    nx(end + 1) = xs(k + 1);
    ny(end + 1) = ys(k + 1);
  end
  xs = nx;
  ys = ny;
  if ~added
    break;
  end
end
plot(xs, ys, varargin{:});
end
