function [x, fval] = fminbnd(fun, a, b, options)
% FMINBND  Golden-section search on [a b] with optional optimset options.
tol = 1e-12;
if nargin >= 4 && isstruct(options)
    if isfield(options, 'TolX') && ~isempty(options.TolX)
        tol = max(double(options.TolX), 1e-15);
    end
end
gr = (sqrt(5) - 1) / 2;
c = b - gr * (b - a);
d = a + gr * (b - a);
fc = fun(c);
fd = fun(d);
for iter = 1:500
    if fc < fd
        b = d; d = c; fd = fc;
        c = b - gr * (b - a);
        fc = fun(c);
    else
        a = c; c = d; fc = fd;
        d = a + gr * (b - a);
        fd = fun(d);
    end
    if (b - a) < tol
        break;
    end
end
x = (a + b) / 2;
fval = fun(x);
end
