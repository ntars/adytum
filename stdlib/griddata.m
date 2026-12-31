function zi = griddata(x, y, z, xi, yi, method)
% GRIDDATA  Interpolate scattered data (nearest implemented; linear requires Delaunay).
if nargin < 6
    method = 'linear';
end
x = x(:); y = y(:); z = z(:);
xi = xi(:); yi = yi(:);
if ~strcmpi(method, 'nearest')
    error('Adytum:Unsupported', 'griddata: linear interpolation requires Delaunay triangulation (not implemented in 1.x)');
end
zi = zeros(size(xi));
for q = 1:numel(xi)
    best = 1;
    bd = (x(1) - xi(q))^2 + (y(1) - yi(q))^2;
    for k = 2:numel(x)
        d = (x(k) - xi(q))^2 + (y(k) - yi(q))^2;
        if d < bd
            bd = d; best = k;
        end
    end
    zi(q) = z(best);
end
end
