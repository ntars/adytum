function h = fsurf(f, interval)
% FSURF  Surface plot of a function of two variables.
if nargin < 2 || isempty(interval), interval = [-5 5 -5 5]; end
if numel(interval) == 2, interval = [interval(1) interval(2) interval(1) interval(2)]; end
nx = 40; ny = 40;
xs = linspace(interval(1), interval(2), nx);
ys = linspace(interval(3), interval(4), ny);
X = zeros(ny, nx); Y = zeros(ny, nx); Z = zeros(ny, nx);
for i = 1:ny
    for j = 1:nx
        X(i, j) = xs(j); Y(i, j) = ys(i); Z(i, j) = f(xs(j), ys(i));
    end
end
h = surf(X, Y, Z);
end
