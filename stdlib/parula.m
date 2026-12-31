function c = parula(n)
% PARULA  Perceptually uniform blue-to-yellow colormap.
if nargin < 1 || isempty(n)
    n = 64;
end
n = max(1, round(n));
stops = [0.2422 0.1504 0.6603;
         0.1210 0.5612 0.9940;
         0.2486 0.7992 0.6226;
         0.9490 0.8210 0.2276;
         0.9769 0.9839 0.0805];
pos = linspace(0, 1, size(stops, 1));
t = linspace(0, 1, n)';
c = zeros(n, 3);
for k = 1:3
    c(:, k) = interp1(pos, stops(:, k), t, 'linear');
end
end
