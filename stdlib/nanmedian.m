function y = nanmedian(x)
% NANMEDIAN  Median ignoring NaN.
v = x(~isnan(x));
if isempty(v)
    y = NaN;
else
    y = median(v);
end
end
