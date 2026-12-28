function k = binoinv(p, n, prob)
% BINOINV  Inverse binomial CDF (smallest k with binocdf(k, n, prob) >= p).
if p <= 0
    k = 0;
    return;
end
k = 0;
while k < n && binocdf(k, n, prob) < p
    k = k + 1;
end
end
