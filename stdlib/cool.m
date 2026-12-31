function c = cool(n)
% COOL  Cyan-to-magenta colormap.
if nargin < 1 || isempty(n)
    n = 64;
end
n = max(1, round(n));
t = linspace(0, 1, n)';
c = [t, 1 - t, ones(n, 1)];
end
