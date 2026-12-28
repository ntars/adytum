function n = base2dec(s, base)
% BASE2DEC  Convert a base-B digit string to a decimal number.
s = strtrim(s);
digits = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ';
n = 0;
for k = 1:numel(s)
    pos = strfind(digits, upper(s(k)));
    if isempty(pos)
        error('Adytum:InvalidArgument', 'base2dec: invalid digit');
    end
    d = pos(1) - 1;
    if d >= base
        error('Adytum:InvalidArgument', 'base2dec: digit out of range for base');
    end
    n = n * base + d;
end
end
