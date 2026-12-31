function y = cospi(x)
% COSPI  cos(pi*x) with exact values at half-integers.
y = cos(pi * x);
y(x == fix(x)) = (-1) .^ x(x == fix(x));
end
