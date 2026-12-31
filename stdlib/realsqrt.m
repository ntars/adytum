function y = realsqrt(x)
% REALSQRT  Square root restricted to real results.
if any(x(:) < 0)
    error('Adytum:InvalidArgument', 'realsqrt: input must be nonnegative');
end
y = sqrt(x);
end
