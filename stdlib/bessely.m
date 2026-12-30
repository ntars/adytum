function y = bessely(nu, x)
% BESSELY  Bessel function of the second kind Y_nu(x) for integer nu.
%   y = bessely(nu, x): nu must be an integer (0, 1, 2, ...); non-integer
%   orders raise Adytum:Unsupported. x must be > 0 (Adytum:InvalidArgument).
%   Uses the standard series for Y0/Y1 (small x) with the Y_{n+1} recurrence,
%   and the Hankel asymptotic expansion for x >= 12.
    if nargin < 2
        error('Adytum:InvalidArgument', 'bessely: expected (nu, x)');
    end
    if ~isnumeric(nu) || ~isnumeric(x)
        error('Adytum:InvalidArgument', 'bessely: nu and x must be numeric');
    end
    nu = nu(1);
    if abs(nu - round(nu)) > 0
        error('Adytum:Unsupported', 'bessely: non-integer order is not supported');
    end
    if any(x(:) <= 0)
        error('Adytum:InvalidArgument', 'bessely: x must be positive');
    end
    n = round(nu);
    neg = n < 0;
    n = abs(n);
    y = zeros(size(x));
    for i = 1:numel(x)
        xx = x(i);
        if xx >= 12
            y0 = y_asym(0, xx);
            y1 = y_asym(1, xx);
        else
            [y0, y1] = y_series01(xx);
        end
        if n == 0
            val = y0;
        elseif n == 1
            val = y1;
        else
            ym = y0; yc = y1;
            for k = 1:n - 1
                yn = (2 * k / xx) * yc - ym;
                ym = yc; yc = yn;
            end
            val = yc;
        end
        if neg && mod(n, 2) == 1
            val = -val;
        end
        y(i) = val;
    end
end

function [y0, y1] = y_series01(x)
    gam = 0.5772156649015328606065120900824;
    c2pi = 0.6366197723675813430755350534901;
    j0 = besselj(0, x);
    j1 = besselj(1, x);
    z = x / 2;
    t = 1.0;
    h = 0.0;
    s0 = 0.0;
    s1 = 0.0;
    for k = 1:80
        t = -t * z * z / (k * k);
        h = h + 1 / k;
        s0 = s0 - t * h;
        s1 = s1 - t * h * k;
    end
    lnx = log(z) + gam;
    y0 = c2pi * lnx * j0 + c2pi * s0;
    y1 = c2pi * lnx * j1 - c2pi * j0 / x - (2 * c2pi) * s1 / x;
end

function v = y_asym(nu, x)
    mu = 4 * nu * nu;
    z = 8 * x;
    p = 1 - (mu - 1) * (mu - 9) / (2 * z * z) ...
        + (mu - 1) * (mu - 9) * (mu - 25) * (mu - 49) / (24 * z^4);
    q = (mu - 1) / z ...
        - (mu - 1) * (mu - 9) * (mu - 25) / (6 * z^3) ...
        + (mu - 1) * (mu - 9) * (mu - 25) * (mu - 49) * (mu - 81) / (120 * z^5);
    w = x - nu * pi / 2 - pi / 4;
    v = sqrt(2 / (pi * x)) * (sin(w) * p + cos(w) * q);
end
