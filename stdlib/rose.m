function h = rose(theta, nbins)
% ROSE  Polar histogram of angles.
if nargin < 2, nbins = 20; end
theta = theta(:);
bin = floor(mod(theta, 2*pi) / (2*pi) * nbins) + 1;
bin(bin > nbins) = nbins;
bin(bin < 1) = 1;
counts = zeros(1, nbins);
for k = 1:numel(bin)
    counts(bin(k)) = counts(bin(k)) + 1;
end
centers = ((0:nbins-1) + 0.5) * (2*pi / nbins);
h = polar(centers, counts);
hold on;
plot(0, 0, 'k.');
hold off;
end
