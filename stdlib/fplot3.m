function h = fplot3(fx, fy, fz, interval, varargin)
% FPLOT3  Plot a parametric 3-D curve over an interval.
if nargin < 4 || isempty(interval)
    interval = [-5 5];
end
t = linspace(interval(1), interval(2), 200);
X = zeros(size(t)); Y = zeros(size(t)); Z = zeros(size(t));
for k = 1:numel(t)
    X(k) = fx(t(k));
    Y(k) = fy(t(k));
    Z(k) = fz(t(k));
end
h = plot3(X, Y, Z, varargin{:});
end
