function x = hex2num(h)
% HEX2NUM  Convert 16-digit IEEE 754 hex strings to double precision values.
% x = hex2num(h) parses lowercase or uppercase hexadecimal characters.
if iscell(h)
    x = zeros(size(h));
    for k = 1:numel(h)
        x(k) = hex2num(h{k});
    end
    return;
end
if ~ischar(h)
    error('Adytum:InvalidArgument', 'hex2num: expected a character input');
end
if size(h, 1) > 1
    n = size(h, 1);
    x = zeros(n, 1);
    for k = 1:n
        x(k) = hex2num(h(k, :));
    end
    return;
end
if numel(h) ~= 16
    error('Adytum:InvalidArgument', 'hex2num: expected 16 hexadecimal digits');
end
hi = 0;
for i = 1:3
    hi = hi * 16 + hexnibble(h(i));
end
mant = 0;
for i = 4:16
    mant = mant * 16 + hexnibble(h(i));
end
sign_bit = floor(hi / 2048);
E = hi - sign_bit * 2048;
if E == 2047
    if mant == 0
        if sign_bit
            x = -Inf;
        else
            x = Inf;
        end
    else
        x = NaN;
    end
    return;
end
if E == 0
    if mant == 0
        if sign_bit
            x = -1 * 0;
        else
            x = 0;
        end
    else
        x = mant * 2^-1074;
        if sign_bit
            x = -x;
        end
    end
else
    val = (1 + mant / 2^52) * 2^(E - 1023);
    if sign_bit
        x = -val;
    else
        x = val;
    end
end
end

function v = hexnibble(c)
d = double(c);
if d >= 48 && d <= 57
    v = d - 48;
elseif d >= 97 && d <= 102
    v = d - 87;
elseif d >= 65 && d <= 70
    v = d - 55;
else
    error('Adytum:InvalidArgument', 'hex2num: invalid hexadecimal digit');
end
end
