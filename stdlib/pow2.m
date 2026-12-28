function y = pow2(x, e)
% POW2  2.^x, or x .* 2.^e with two arguments.
if nargin < 2
    y = 2 .^ x;
else
    y = x .* (2 .^ e);
end
end
