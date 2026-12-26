function [t, y] = ode23(f, tspan, y0, varargin)
% ODE23  Adaptive Bogacki-Shampine 3(2) Runge-Kutta solver for y' = f(t, y).
%   [t, y] = ode23(f, [t0 tf], y0) integrates from t0 to tf.
%   Optional name-value pairs 'RelTol', 'AbsTol', 'MaxStep' as in ode45.

reltol = 1e-3;
abstol = 1e-6;
maxstep = Inf;
i = 1;
while i <= numel(varargin) - 1
    name = varargin{i};
    if ischar(name) && strcmpi(name, 'RelTol'), reltol = varargin{i + 1}; end
    if ischar(name) && strcmpi(name, 'AbsTol'), abstol = varargin{i + 1}; end
    if ischar(name) && strcmpi(name, 'MaxStep'), maxstep = varargin{i + 1}; end
    i = i + 2;
end

t0 = tspan(1);
tf = tspan(2);
y = y0(:)';
t = t0;
tout = t0;
yout = y;

h = (tf - t0) / 100;
if h <= 0
    h = 1e-6;
end

while t < tf - 1e-15
    if t + h > tf
        h = tf - t;
    end
    k1 = f(t, y)';
    k2 = f(t + h/2, y + h*(1/2*k1))';
    k3 = f(t + 3*h/4, y + h*(3/4*k2))';
    k4 = f(t + h, y + h*(2/9*k1 + 1/3*k2 + 4/9*k3))';

    y3 = y + h*(2/9*k1 + 1/3*k2 + 4/9*k3);
    y2 = y + h*(7/24*k1 + 1/4*k2 + 1/3*k3 + 1/8*k4);
    err = max(abs(y3 - y2) ./ (abstol + reltol * abs(y3)));

    if err <= 1
        t = t + h;
        y = y3;
        tout(end + 1, 1) = t;
        yout(end + 1, :) = y;
        if err <= 1e-16
            fac = 5;
        else
            fac = 0.9 * err^(-1/3);
        end
        hnext = h * min(5, max(0.2, fac));
    else
        hnext = h * max(0.1, 0.9 * err^(-1/3));
    end
    if hnext > maxstep
        hnext = maxstep;
    end
    h = hnext;
    if h < 1e-14
        break;
    end
end

t = tout;
y = yout;
end
