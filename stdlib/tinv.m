function x = tinv(p, v)
% TINV  Inverse Student t CDF via Newton iteration.
if p == 0.5
    x = 0;
    return;
end
if p < 0.5
    x = -tinv(1 - p, v);
    return;
end
x = 1;
for k = 1:200
    f = tcdf(x, v) - p;
    if abs(f) < 1e-12
        break;
    end
    d = tpdf(x, v);
    if d <= 0
        break;
    end
    x = x - f / d;
    if x < 0
        x = 0.1;
    end
end
end
