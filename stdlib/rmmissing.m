function y = rmmissing(x)
% RMMISSING  Remove NaN elements from a vector.
x = x(:);
y = x(~isnan(x));
end
