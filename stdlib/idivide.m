function y = idivide(a, b, op)
% IDIVIDE  Integer division with rounding mode ('fix' default, 'floor','ceil','round').
if nargin < 2
    error('Adytum:InvalidCall', 'idivide: expected at least two inputs');
end
if nargin < 3 || isempty(op)
    op = 'fix';
end
key = lower(char(op));
q = double(a) ./ double(b);
switch key
    case 'fix'
        y = fix(q);
    case 'floor'
        y = floor(q);
    case 'ceil'
        y = ceil(q);
    case 'round'
        y = round(q);
    otherwise
        error('Adytum:InvalidArgument', 'idivide: unknown rounding mode');
end
if isinteger(a)
    cls = class(a);
elseif isinteger(b)
    cls = class(b);
else
    return;
end
switch cls
    case 'int8', y = int8(y);
    case 'int16', y = int16(y);
    case 'int32', y = int32(y);
    case 'int64', y = int64(y);
    case 'uint8', y = uint8(y);
    case 'uint16', y = uint16(y);
    case 'uint32', y = uint32(y);
    case 'uint64', y = uint64(y);
end
end
