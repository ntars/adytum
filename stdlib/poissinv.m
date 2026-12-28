function k = poissinv(p, lam)
% POISSINV  Inverse Poisson CDF (smallest k with poisscdf(k, lam) >= p).
if p <= 0
    k = 0;
    return;
end
k = 0;
while poisscdf(k, lam) < p && k < 100000
    k = k + 1;
end
end
