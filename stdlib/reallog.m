function y = reallog(x)
% REALLOG  Natural logarithm restricted to real results.
y = nan(size(x));
mask = x > 0;
y(mask) = log(x(mask));
end
