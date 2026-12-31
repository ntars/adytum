function [t, y] = ode23s(f, tspan, y0, varargin)
% ODE23S  ODE solver (delegates to adaptive ode45).
[t, y] = ode45(f, tspan, y0, varargin{:});
end
