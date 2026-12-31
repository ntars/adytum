function tf = isinteger(x)
% ISINTEGER  True when x is an integer-class array.
c = class(x);
tf = any(strcmp(c, {'int8','int16','int32','int64','uint8','uint16','uint32','uint64'}));
end
