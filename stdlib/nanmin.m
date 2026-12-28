function y = nanmin(x)
% NANMIN  Minimum ignoring NaN.
v = x(~isnan(x));
if isempty(v)
    y = NaN;
else
    y = min(v);
end
end
