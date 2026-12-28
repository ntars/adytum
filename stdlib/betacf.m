function h = betacf(a, b, x)
% BETACF  Continued fraction for the incomplete beta function (Lentz).
maxit = 200;
eps = 3e-14;
fpmin = 1e-300;
qab = a + b;
qap = a + 1;
qam = a - 1;
c = 1;
d = 1 - qab * x / qap;
if abs(d) < fpmin
    d = fpmin;
end
d = 1 / d;
h = d;
for m = 1:maxit
    m2 = 2 * m;
    aa = m * (b - m) * x / ((qam + m2) * (a + m2));
    d = 1 + aa * d;
    if abs(d) < fpmin
        d = fpmin;
    end
    c = 1 + aa / c;
    if abs(c) < fpmin
        c = fpmin;
    end
    d = 1 / d;
    h = h * d * c;
    aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
    d = 1 + aa * d;
    if abs(d) < fpmin
        d = fpmin;
    end
    c = 1 + aa / c;
    if abs(c) < fpmin
        c = fpmin;
    end
    d = 1 / d;
    del = d * c;
    h = h * del;
    if abs(del - 1) < eps
        return;
    end
end
end
