function y = nanprod(x)
% NANPROD  Product ignoring NaN values.
x(isnan(x)) = 1;
y = prod(x);
end
