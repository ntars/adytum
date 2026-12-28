function y = expm1(x)
% EXPM1  exp(x) - 1; Taylor series for |x| < 1e-5.
y = exp(x) - 1;
if numel(x) == 1
    if abs(x) < 1e-5
        y = x + x^2 / 2 + x^3 / 6 + x^4 / 24;
    end
    return;
end
mask = abs(x) < 1e-5;
if any(mask(:))
    t = x(mask);
    y(mask) = t + t.^2 / 2 + t.^3 / 6 + t.^4 / 24;
end
end
