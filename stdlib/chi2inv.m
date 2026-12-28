function x = chi2inv(p, v)
% CHI2INV  Inverse chi-square CDF via Newton iteration.
if p <= 0
    x = 0;
    return;
end
x = v;
for k = 1:200
    f = chi2cdf(x, v) - p;
    if abs(f) < 1e-12
        break;
    end
    d = chi2pdf(x, v);
    if d <= 0
        break;
    end
    xn = x - f / d;
    if xn <= 0
        xn = x / 2;
    end
    x = xn;
end
end
