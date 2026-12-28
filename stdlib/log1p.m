function y = log1p(x)
% LOG1P  log(1 + x); Taylor series for |x| < 1e-5.
y = log(1 + x);
if numel(x) == 1
    if abs(x) < 1e-5
        y = x - x^2 / 2 + x^3 / 3 - x^4 / 4;
    end
    return;
end
mask = abs(x) < 1e-5;
if any(mask(:))
    t = x(mask);
    y(mask) = t - t.^2 / 2 + t.^3 / 3 - t.^4 / 4;
end
end
