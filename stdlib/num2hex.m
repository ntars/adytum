function h = num2hex(x)
% NUM2HEX  Convert double precision values to 16-digit IEEE 754 hex strings.
% h = num2hex(x) returns lowercase hexadecimal characters for the IEEE 754
% binary64 representation; arrays return one 16-character row per element.
if ~isnumeric(x)
    error('Adytum:InvalidArgument', 'num2hex: expected a numeric input');
end
xd = double(x);
n = numel(xd);
if n == 1
    h = d2h(xd);
    return;
end
h = char(zeros(n, 16));
for k = 1:n
    h(k, :) = d2h(xd(k));
end
end

function s = d2h(v)
hexd = '0123456789abcdef';
if isnan(v)
    s = '7ff8000000000000';
    return;
end
if isinf(v)
    if v < 0
        s = 'fff0000000000000';
    else
        s = '7ff0000000000000';
    end
    return;
end
neg = (v < 0) || (v == 0 && 1 / v < 0);
ax = abs(v);
if ax == 0
    hi = neg * 2048;
    mant = 0;
elseif ax < 2^-1022
    hi = neg * 2048;
    mant = round(ax / 2^-1074);
else
    e = floor(log2(ax));
    p2 = 2^e;
    if isinf(p2)
        e = e - 1;
        p2 = 2^e;
    end
    while ax >= 2 * p2
        e = e + 1;
        p2 = 2 * p2;
    end
    while ax < p2
        e = e - 1;
        p2 = p2 / 2;
    end
    m = ax / p2;
    E = e + 1023;
    mant = round((m - 1) * 2^52);
    if mant >= 2^52
        mant = 0;
        E = E + 1;
    end
    hi = neg * 2048 + E;
end
d1 = floor(hi / 256);
r = hi - d1 * 256;
d2 = floor(r / 16);
d3 = r - d2 * 16;
s = [hexd(d1 + 1) hexd(d2 + 1) hexd(d3 + 1)];
q = 16^12;
for k = 1:13
    d = floor(mant / q);
    mant = mant - d * q;
    q = q / 16;
    s = [s hexd(d + 1)];
end
end
