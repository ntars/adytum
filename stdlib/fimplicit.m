function h = fimplicit(f, interval, varargin)
% FIMPLICIT  Plot the implicit curve f(x,y)=0 over interval [xmin xmax ymin ymax].
if nargin < 2
    interval = [-5 5 -5 5];
end
if numel(interval) == 2
    interval = [interval(1) interval(2) interval(1) interval(2)];
end
nx = 120; ny = 120;
xs = linspace(interval(1), interval(2), nx);
ys = linspace(interval(3), interval(4), ny);
Z = zeros(ny, nx);
for i = 1:ny
    for j = 1:nx
        Z(i, j) = f(xs(j), ys(i));
    end
end
h = contour(xs, ys, Z, [0 0]);
end
