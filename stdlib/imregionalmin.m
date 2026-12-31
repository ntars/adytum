function B = imregionalmin(A)
% IMREGIONALMIN  Regional minima of an image (8-neighbourhood).
[m, n] = size(A);
B = false(m, n);
for r = 1:m
    for c = 1:n
        v = A(r, c);
        ismin = true;
        for dr = -1:1
            for dc = -1:1
                if dr == 0 && dc == 0, continue; end
                rr = r + dr; cc = c + dc;
                if rr >= 1 && rr <= m && cc >= 1 && cc <= n && A(rr, cc) < v
                    ismin = false;
                end
            end
        end
        B(r, c) = ismin;
    end
end
end
