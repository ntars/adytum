function y = realsqrt(x)
% REALSQRT  Square root restricted to real results.
y = nan(size(x));
mask = x >= 0;
y(mask) = sqrt(x(mask));
end
