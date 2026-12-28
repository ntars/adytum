function yi = interp1(x, y, xi, method)
% INTERP1  1-D interpolation: linear (default), 'spline' or 'pchip'.
if nargin < 4
  method = 'linear';
end
if ischar(method)
  if strcmpi(method, 'spline')
    yi = spline(x, y, xi);
    return;
  elseif strcmpi(method, 'pchip') || strcmpi(method, 'cubic')
    yi = pchip(x, y, xi);
    return;
  end
end
x = x(:);
y = y(:);
yi = zeros(size(xi));
for k = 1:numel(xi)
  v = xi(k);
  if v <= x(1)
    idx = 1;
  elseif v >= x(end)
    idx = numel(x) - 1;
  else
    idx = find(x <= v, 1, 'last');
  end
  t = (v - x(idx)) / (x(idx+1) - x(idx));
  yi(k) = y(idx) + t * (y(idx+1) - y(idx));
end
end
