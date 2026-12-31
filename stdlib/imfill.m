function B = imfill(A, varargin)
% IMFILL  Fill holes in a binary image.
if ~islogical(A)
    BW = A ~= 0;
else
    BW = A;
end
[m, n] = size(BW);
outside = false(m, n);
si = []; sj = [];
for i = 1:m
    for j = 1:n
        if (i == 1 || i == m || j == 1 || j == n) && ~BW(i, j) && ~outside(i, j)
            outside(i, j) = true;
            si(end + 1) = i; sj(end + 1) = j;
        end
    end
end
while ~isempty(si)
    ci = si(end); cj = sj(end);
    si(end) = []; sj(end) = [];
    for d = 1:4
        if d == 1, ni = ci - 1; nj = cj;
        elseif d == 2, ni = ci + 1; nj = cj;
        elseif d == 3, ni = ci; nj = cj - 1;
        else, ni = ci; nj = cj + 1;
        end
        if ni >= 1 && ni <= m && nj >= 1 && nj <= n && ~BW(ni, nj) && ~outside(ni, nj)
            outside(ni, nj) = true;
            si(end + 1) = ni; sj(end + 1) = nj;
        end
    end
end
B = BW | (~BW & ~outside);
end
