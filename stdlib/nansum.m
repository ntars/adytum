function y = nansum(x)
% NANSUM  Sum ignoring NaN (0 when empty).
v = x(~isnan(x));
if isempty(v)
    y = 0;
else
    y = sum(v);
end
end
