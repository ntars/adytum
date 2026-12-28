function y = nanmean(x)
% NANMEAN  Mean ignoring NaN.
v = x(~isnan(x));
if isempty(v)
    y = NaN;
else
    y = mean(v);
end
end
