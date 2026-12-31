function Vq = interp3(X, Y, Z, V, Xq, Yq, Zq, method)
% INTERP3  Trilinear / nearest interpolation on a 3-D regular grid.
if nargin < 8
    method = 'linear';
end
xs = unique(X(:));
ys = unique(Y(:));
zs = unique(Z(:));
nx = numel(xs); ny = numel(ys); nz = numel(zs);
xq = Xq(:); yq = Yq(:); zq = Zq(:);
Vq = zeros(size(xq));
for n = 1:numel(xq)
    ix = bracket(xs, xq(n));
    iy = bracket(ys, yq(n));
    iz = bracket(zs, zq(n));
    if strcmpi(method, 'nearest')
        x0 = xs(ix(1)); y0 = ys(iy(1)); z0 = zs(iz(1));
        if ix(2) > ix(1) && abs(xq(n) - xs(ix(2))) < abs(xq(n) - x0), x0 = xs(ix(2)); end
        if iy(2) > iy(1) && abs(yq(n) - ys(iy(2))) < abs(yq(n) - y0), y0 = ys(iy(2)); end
        if iz(2) > iz(1) && abs(zq(n) - zs(iz(2))) < abs(zq(n) - z0), z0 = zs(iz(2)); end
        Vq(n) = val(V, ix_of(xs, x0), iy_of(ys, y0), iz_of(zs, z0), nx, ny);
    else
        [ix1, ix2, tx] = bracket_t(xs, xq(n));
        [iy1, iy2, ty] = bracket_t(ys, yq(n));
        [iz1, iz2, tz] = bracket_t(zs, zq(n));
        c00 = (1 - tx) * val(V, ix1, iy1, iz1, nx, ny) + tx * val(V, ix2, iy1, iz1, nx, ny);
        c10 = (1 - tx) * val(V, ix1, iy2, iz1, nx, ny) + tx * val(V, ix2, iy2, iz1, nx, ny);
        c01 = (1 - tx) * val(V, ix1, iy1, iz2, nx, ny) + tx * val(V, ix2, iy1, iz2, nx, ny);
        c11 = (1 - tx) * val(V, ix1, iy2, iz2, nx, ny) + tx * val(V, ix2, iy2, iz2, nx, ny);
        c0 = (1 - ty) * c00 + ty * c10;
        c1 = (1 - ty) * c01 + ty * c11;
        Vq(n) = (1 - tz) * c0 + tz * c1;
    end
end
end

function idx = bracket(xs, q)
n = numel(xs);
lo = 1;
for i = 1:n
    if xs(i) <= q
        lo = i;
    end
end
hi = min(lo + 1, n);
idx = [lo, hi];
end

function [i1, i2, t] = bracket_t(xs, q)
n = numel(xs);
lo = 1;
for i = 1:n
    if xs(i) <= q
        lo = i;
    end
end
i1 = lo;
i2 = min(lo + 1, n);
if i2 == i1 || xs(i2) == xs(i1)
    t = 0;
else
    t = (q - xs(i1)) / (xs(i2) - xs(i1));
end
end

function k = ix_of(xs, v)
k = 1;
for i = 1:numel(xs)
    if xs(i) == v
        k = i;
    end
end
end

function k = iy_of(ys, v)
k = ix_of(ys, v);
end

function k = iz_of(zs, v)
k = ix_of(zs, v);
end

function v = val(V, ix, iy, iz, nx, ny)
% meshgrid layout: rows=y (dim1), cols=x (dim2), pages=z (dim3)
v = V(iy + (ix - 1) * ny + (iz - 1) * ny * nx);
end
