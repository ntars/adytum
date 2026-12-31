function [t, y] = ode23t(f, tspan, y0, varargin)
% ODE23T  ODE solver (delegates to adaptive ode45).
[t, y] = ode45(f, tspan, y0, varargin{:});
end
