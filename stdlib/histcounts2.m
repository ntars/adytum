function N = histcounts2(x, y, xe, ye)
% HISTCOUNTS2  2-D histogram counts with explicit bin edges.
x = x(:);
y = y(:);
nx = numel(xe) - 1;
ny = numel(ye) - 1;
N = zeros(nx, ny);
for k = 1:numel(x)
    vx = x(k);
    vy = y(k);
    ix = 0;
    for i = 1:nx
        if (vx >= xe(i) && vx < xe(i + 1)) || (i == nx && vx == xe(nx + 1))
            ix = i;
            break;
        end
    end
    iy = 0;
    for j = 1:ny
        if (vy >= ye(j) && vy < ye(j + 1)) || (j == ny && vy == ye(ny + 1))
            iy = j;
            break;
        end
    end
    if ix > 0 && iy > 0
        N(ix, iy) = N(ix, iy) + 1;
    end
end
end
