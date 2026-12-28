function B = medfilt2(A, sz)
% MEDFILT2  2-D median filter with window sz = [m n] (default 3x3).
if nargin < 2
    sz = [3 3];
end
m = sz(1);
n = sz(2);
[rows, cols] = size(A);
B = zeros(rows, cols);
hm = floor(m / 2);
hn = floor(n / 2);
for r = 1:rows
    for c = 1:cols
        r1 = max(1, r - hm);
        r2 = min(rows, r + hm);
        c1 = max(1, c - hn);
        c2 = min(cols, c + hn);
        block = A(r1:r2, c1:c2);
        B(r, c) = median(block(:));
    end
end
end
