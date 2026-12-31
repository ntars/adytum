function h = polar(theta, rho, varargin)
% POLAR  Polar plot converted to Cartesian coordinates.
theta = theta(:);
if numel(rho) == 1
    rho = rho * ones(size(theta));
else
    rho = rho(:);
end
x = rho .* cos(theta);
y = rho .* sin(theta);
h = plot(x, y, varargin{:});
end
