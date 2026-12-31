function [t, y] = ode23tb(f, tspan, y0, varargin)
% ODE23TB  ODE solver (delegates to adaptive ode45).
[t, y] = ode45(f, tspan, y0, varargin{:});
end
