function h = fcontour(f, interval)
% FCONTOUR  Contour plot of a function of two variables.
if nargin < 2 || isempty(interval), interval = [-5 5 -5 5]; end
if numel(interval) == 2, interval = [interval(1) interval(2) interval(1) interval(2)]; end
nx = 60; ny = 60;
xs = linspace(interval(1), interval(2), nx);
ys = linspace(interval(3), interval(4), ny);
Z = zeros(ny, nx);
for i = 1:ny
    for j = 1:nx
        Z(i, j) = f(xs(j), ys(i));
    end
end
h = contour(xs, ys, Z);
end
