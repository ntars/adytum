function y = nanvar(x)
% NANVAR  Variance ignoring NaN.
v = x(~isnan(x));
if isempty(v)
    y = NaN;
else
    y = var(v);
end
end
