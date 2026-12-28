function p = unifcdf(x, a, b)
% UNIFCDF  Continuous uniform cumulative distribution on [a, b].
p = zeros(size(x));
for k = 1:numel(x)
    xv = x(k);
    if xv < a
        p(k) = 0;
    elseif xv > b
        p(k) = 1;
    else
        p(k) = (xv - a) / (b - a);
    end
end
end
