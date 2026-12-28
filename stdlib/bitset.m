function y = bitset(x, bit, val)
% BITSET  Set bit at position bit to val (default 1).
if nargin < 3
    val = 1;
end
p = 2 .^ (bit - 1);
cur = mod(floor(x ./ p), 2);
y = x + (val - cur) .* p;
end
