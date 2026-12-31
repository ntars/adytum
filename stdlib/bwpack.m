function BWP = bwpack(BW)
% BWPACK  Pack a binary image into uint32 words (column-major bit order).
% The first row of each column occupies the least significant bit of the
% first uint32 word; rows are zero-padded to a multiple of 32.
B = logical(BW);
if ndims(B) > 2
    error('Adytum:InvalidArgument', 'bwpack: expected a 2-D binary image');
end
[m, n] = size(B);
words = ceil(m / 32);
acc = zeros(words, n);
for j = 1:n
    for i = 1:m
        if B(i, j)
            w = floor((i - 1) / 32) + 1;
            bit = mod(i - 1, 32);
            acc(w, j) = acc(w, j) + 2^bit;
        end
    end
end
BWP = uint32(acc);
end
