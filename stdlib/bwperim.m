function B = bwperim(BW)
% BWPERIM  Boundary pixels of a binary image.
BW = logical(BW);
[m, n] = size(BW);
B = false(m, n);
for r = 1:m
    for c = 1:n
        if ~BW(r, c), continue; end
        isb = false;
        for d = 1:4
            if d == 1, rr = r - 1; cc = c;
            elseif d == 2, rr = r + 1; cc = c;
            elseif d == 3, rr = r; cc = c - 1;
            else, rr = r; cc = c + 1;
            end
            if rr < 1 || rr > m || cc < 1 || cc > n || ~BW(rr, cc)
                isb = true;
            end
        end
        B(r, c) = isb;
    end
end
end
