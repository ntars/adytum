function y = bitset(x, bit, val)
% BITSET  Set bit at position bit to val (default 1).
if nargin < 3
    val = 1;
end
xd = double(x);
p = 2 .^ (bit - 1);
cur = mod(floor(xd ./ p), 2);
yd = xd + (double(val) - cur) .* p;
if isinteger(x)
    y = cast_like(yd, x);
else
    y = yd;
end
end

function y = cast_like(v, x)
c = class(x);
if strcmp(c, 'int8'), y = int8(v);
elseif strcmp(c, 'uint8'), y = uint8(v);
elseif strcmp(c, 'int16'), y = int16(v);
elseif strcmp(c, 'uint16'), y = uint16(v);
elseif strcmp(c, 'int32'), y = int32(v);
elseif strcmp(c, 'uint32'), y = uint32(v);
elseif strcmp(c, 'int64'), y = int64(v);
elseif strcmp(c, 'uint64'), y = uint64(v);
else, y = v;
end
end
