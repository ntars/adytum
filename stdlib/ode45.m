function [t, y] = ode45(f, tspan, y0, varargin)
% ODE45  Adaptive Dormand-Prince 5(4) Runge-Kutta solver for y' = f(t, y).
%   [t, y] = ode45(f, [t0 tf], y0) integrates from t0 to tf.
%   [t, y] = ode45(f, [t0 tf], y0, 'RelTol', rt, 'AbsTol', at)
%   or 'MaxStep', hmax.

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
n = numel(y);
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
    k2 = f(t + h/5, y + h*(1/5*k1))';
    k3 = f(t + 3*h/10, y + h*(3/40*k1 + 9/40*k2))';
    k4 = f(t + 4*h/5, y + h*(44/45*k1 - 56/15*k2 + 32/9*k3))';
    k5 = f(t + 8*h/9, y + h*(19372/6561*k1 - 25360/2187*k2 + 64448/6561*k3 - 212/729*k4))';
    k6 = f(t + h, y + h*(9017/3168*k1 - 355/33*k2 + 46732/5247*k3 + 49/176*k4 - 5103/18656*k5))';
    k7 = f(t + h, y + h*(35/384*k1 + 500/1113*k3 + 125/192*k4 - 2187/6784*k5 + 11/84*k6))';

    y5 = y + h*(35/384*k1 + 500/1113*k3 + 125/192*k4 - 2187/6784*k5 + 11/84*k6);
    y4 = y + h*(5179/57600*k1 + 7571/16695*k3 + 393/640*k4 - 92097/339200*k5 + 187/2100*k6 + 1/40*k7);
    err = max(abs(y5 - y4) ./ (abstol + reltol * abs(y5)));

    if err <= 1
        t = t + h;
        y = y5;
        tout(end + 1, 1) = t;
        yout(end + 1, :) = y;
        if err <= 1e-16
            fac = 5;
        else
            fac = 0.9 * err^(-1/5);
        end
        hnext = h * min(5, max(0.2, fac));
    else
        hnext = h * max(0.1, 0.9 * err^(-1/5));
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
