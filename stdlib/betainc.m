function y = betainc(x, a, b)
% BETAINC  Regularized incomplete beta function I_x(a, b).
y = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if xv <= 0
        y(k) = 0;
    elseif xv >= 1
        y(k) = 1;
    else
        bt = exp(gammaln(a + b) - gammaln(a) - gammaln(b) + a * log(xv) + b * log(1 - xv));
        if xv < (a + 1) / (a + b + 2)
            y(k) = bt * betacf(a, b, xv) / a;
        else
            y(k) = 1 - bt * betacf(b, a, 1 - xv) / b;
        end
    end
end
end
