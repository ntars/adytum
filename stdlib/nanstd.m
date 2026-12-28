function y = nanstd(x)
% NANSTD  Standard deviation ignoring NaN.
v = x(~isnan(x));
if isempty(v)
    y = NaN;
else
    y = std(v);
end
end
