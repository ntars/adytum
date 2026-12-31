function c = jet(n)
% JET  Standard jet colormap (blue-cyan-yellow-red).
if nargin < 1 || isempty(n)
    n = 64;
end
n = max(1, round(n));
t = linspace(0, 1, n)';
r = min(max(1.5 - abs(4 * t - 3), 0), 1);
g = min(max(1.5 - abs(4 * t - 2), 0), 1);
b = min(max(1.5 - abs(4 * t - 1), 0), 1);
c = [r g b];
end
