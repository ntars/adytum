function y = reallog(x)
% REALLOG  Natural logarithm restricted to real results.
if any(x(:) < 0)
    error('Adytum:InvalidArgument', 'reallog: input must be nonnegative');
end
y = log(x);
end
