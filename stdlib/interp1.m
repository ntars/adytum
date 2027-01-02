function yi = interp1(x, y, xi, method, extrap)
% INTERP1  1-D interpolation: linear (default), nearest, spline, pchip.
%   Out-of-range query points return NaN unless extrapolation is requested
%   with a fifth argument 'extrap'.
if nargin < 4 || isempty(method)
    method = 'linear';
end
do_extrap = false;
if nargin >= 5 && ischar(extrap)
    do_extrap = strcmpi(extrap, 'extrap');
end
if ischar(method) && strcmpi(method, 'extrap')
    do_extrap = true;
    method = 'linear';
end
x = x(:);
y = y(:);
if numel(x) > 1 && any(diff(x) == 0)
    error('Adytum:InvalidArgument', 'interp1: Sample points must be unique');
end
if numel(x) ~= numel(y)
    error('Adytum:InvalidArgument', 'interp1: X and Y must have the same length');
end
xi_sz = size(xi);
xi_v = xi(:)';
n = numel(x);
if strcmpi(method, 'spline') || strcmpi(method, 'pchip') || strcmpi(method, 'cubic')
    if strcmpi(method, 'spline')
        yi_v = spline(x, y, xi_v);
    else
        yi_v = pchip(x, y, xi_v);
    end
    if ~do_extrap
        out = xi_v < x(1) | xi_v > x(end);
        yi_v(out) = NaN;
    end
    yi = reshape(yi_v, xi_sz);
    return;
end
yi_v = zeros(size(xi_v));
for k = 1:numel(xi_v)
    v = xi_v(k);
    if v < x(1) || v > x(end)
        if do_extrap && n >= 2
            if v < x(1)
                idx = 1;
            else
                idx = n - 1;
            end
            t = (v - x(idx)) / (x(idx+1) - x(idx));
            yi_v(k) = y(idx) + t * (y(idx+1) - y(idx));
        else
            yi_v(k) = NaN;
        end
        continue;
    end
    if strcmpi(method, 'nearest')
        [~, idx] = min(abs(x - v));
        yi_v(k) = y(idx);
        continue;
    end
    if strcmpi(method, 'previous')
        idx = find(x <= v, 1, 'last');
        yi_v(k) = y(idx);
        continue;
    end
    if strcmpi(method, 'next')
        idx = find(x >= v, 1, 'first');
        yi_v(k) = y(idx);
        continue;
    end
    if n == 1
        yi_v(k) = y(1);
        continue;
    end
    if v == x(end)
        idx = n - 1;
    else
        idx = find(x <= v, 1, 'last');
        idx = max(1, min(n - 1, idx));
    end
    t = (v - x(idx)) / (x(idx+1) - x(idx));
    yi_v(k) = y(idx) + t * (y(idx+1) - y(idx));
end
yi = reshape(yi_v, xi_sz);
end
