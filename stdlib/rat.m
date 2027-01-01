function [n, d] = rat(x, tol)
% RAT  Rational approximation of x via continued fractions.
%   [n, d] = rat(x) returns numerator and denominator arrays such that
%   abs(x - n./d) <= tol (default 1e-6 * max(abs(x))).
if nargin < 2
    tol = 1e-6 * max(abs(x(:)));
    if tol == 0
        tol = 1e-6;
    end
end
want_char = nargout <= 1;
n = zeros(size(x));
d = ones(size(x));
for k = 1:numel(x)
    v = x(k);
    sgn = 1;
    if v < 0
        sgn = -1;
        v = -v;
    end
    p0 = 0;
    p1 = 1;
    q0 = 1;
    q1 = 0;
    b = v;
    for iter = 1:40
        a = floor(b);
        p2 = a * p1 + p0;
        q2 = a * q1 + q0;
        if abs(v - p2 / q2) <= tol
            n(k) = sgn * p2;
            d(k) = q2;
            break;
        end
        p0 = p1;
        p1 = p2;
        q0 = q1;
        q1 = q2;
        frac = b - a;
        if frac == 0
            n(k) = sgn * p2;
            d(k) = q2;
            break;
        end
        b = 1 / frac;
        n(k) = sgn * p2;
        d(k) = q2;
    end
end
if want_char
    if numel(x) == 1
        if d == 1
            n = sprintf('%d', n);
        else
            n = sprintf('%d/%d', n, d);
        end
    else
        parts = cell(1, numel(n));
        for k = 1:numel(n)
            if d(k) == 1
                parts{k} = sprintf('%d', n(k));
            else
                parts{k} = sprintf('%d/%d', n(k), d(k));
            end
        end
        n = char(parts);
    end
    d = [];
end
end
