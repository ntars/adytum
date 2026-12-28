function y = fpdf(x, d1, d2)
% FPDF  F probability density function.
y = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if xv < 0
        y(k) = 0;
    elseif xv == 0
        if d1 == 2
            y(k) = 1;
        elseif d1 > 2
            y(k) = 0;
        else
            y(k) = Inf;
        end
    else
        num = sqrt((d1 * xv) ^ d1 * d2 ^ d2 / (d1 * xv + d2) ^ (d1 + d2));
        y(k) = num / (xv * beta(d1 / 2, d2 / 2));
    end
end
end
