function [t, y] = ode15s(f, tspan, y0, varargin)
% ODE15S  ODE solver (delegates to adaptive ode45).
[t, y] = ode45(f, tspan, y0, varargin{:});
end
