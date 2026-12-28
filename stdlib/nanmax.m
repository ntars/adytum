function y = nanmax(x)
% NANMAX  Maximum ignoring NaN.
v = x(~isnan(x));
if isempty(v)
    y = NaN;
else
    y = max(v);
end
end
