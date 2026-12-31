function [t, y] = ode113(f, tspan, y0, varargin)
% ODE113  ODE solver (delegates to adaptive ode45).
[t, y] = ode45(f, tspan, y0, varargin{:});
end
