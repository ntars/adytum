function x = finv(p, d1, d2)
% FINV  Inverse F CDF via Newton iteration.
if p <= 0
    x = 0;
    return;
end
x = 1;
for k = 1:200
    f = fcdf(x, d1, d2) - p;
    if abs(f) < 1e-12
        break;
    end
    d = fpdf(x, d1, d2);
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
