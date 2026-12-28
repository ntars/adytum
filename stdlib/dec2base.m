function s = dec2base(n, base)
% DEC2BASE  Decimal non-negative integer to a base-B string.
digits = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ';
n = floor(n);
if n == 0
    s = '0';
    return;
end
s = '';
while n > 0
    d = mod(n, base);
    s = [digits(d + 1) s];
    n = floor(n / base);
end
end
