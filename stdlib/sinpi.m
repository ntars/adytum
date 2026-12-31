function y = sinpi(x)
% SINPI  sin(pi*x) with exact zeros at integers.
y = sin(pi * x);
y(x == fix(x)) = 0;
end
