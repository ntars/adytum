function BW = bwunpack(BWP, m)
% BWUNPACK  Unpack uint32 packed binary image into a logical matrix.
% BW = bwunpack(BWP, m) returns the first m rows of the unpacked image;
% column-major bit order matches bwpack. Without m, all 32*rows bits are used.
if ndims(BWP) > 2
    error('Adytum:InvalidArgument', 'bwunpack: expected a 2-D packed image');
end
[words, n] = size(BWP);
if nargin < 2 || isempty(m)
    m = words * 32;
end
if m > words * 32
    error('Adytum:InvalidArgument', 'bwunpack: m exceeds packed row capacity');
end
BW = false(m, n);
for j = 1:n
    for i = 1:m
        w = floor((i - 1) / 32) + 1;
        bit = mod(i - 1, 32);
        val = floor(double(BWP(w, j)) / 2^bit);
        BW(i, j) = mod(val, 2) == 1;
    end
end
end
