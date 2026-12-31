function B = imerode(A, se)
% IMERODE  Binary/numeric morphological erosion with a strel struct.
r = 1;
if isstruct(se) && isfield(se, 'radius')
    r = round(se.radius);
end
[m, n] = size(A);
if islogical(A)
    B = false(m, n);
    for i = 1:m
        for j = 1:n
            ok = true;
            for di = -r:r
                for dj = -r:r
                    if di*di + dj*dj <= r*r
                        ii = i + di; jj = j + dj;
                        if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                            if ~A(ii, jj), ok = false; end
                        end
                    end
                end
            end
            B(i, j) = ok;
        end
    end
else
    B = zeros(size(A));
    for i = 1:m
        for j = 1:n
            v = Inf;
            for di = -r:r
                for dj = -r:r
                    if di*di + dj*dj <= r*r
                        ii = i + di; jj = j + dj;
                        if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                            v = min(v, A(ii, jj));
                        end
                    end
                end
            end
            B(i, j) = v;
        end
    end
end
end
