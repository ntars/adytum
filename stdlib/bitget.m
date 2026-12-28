function y = bitget(x, bit)
% BITGET  Value of bit at position bit (1 = least significant).
y = mod(floor(x ./ 2 .^ (bit - 1)), 2);
end
