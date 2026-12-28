function p = tcdf(x, v)
% TCDF  Student t cumulative distribution function.
p = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if xv == 0
        p(k) = 0.5;
    elseif xv > 0
        z = v / (v + xv * xv);
        p(k) = 1 - 0.5 * betainc(z, v / 2, 0.5);
    else
        z = v / (v + xv * xv);
        p(k) = 0.5 * betainc(z, v / 2, 0.5);
    end
end
end
