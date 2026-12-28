function y = chi2pdf(x, v)
% CHI2PDF  Chi-square probability density function.
y = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if xv < 0
        y(k) = 0;
    elseif xv == 0
        if v == 2
            y(k) = 0.5;
        elseif v > 2
            y(k) = 0;
        else
            y(k) = Inf;
        end
    else
        y(k) = xv ^ (v / 2 - 1) * exp(-xv / 2) / (2 ^ (v / 2) * gamma(v / 2));
    end
end
end
