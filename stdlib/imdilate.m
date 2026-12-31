function B = imdilate(A, se)
% IMDILATE  Binary/numeric morphological dilation with a strel struct.
r = se_radius(se);
[m, n] = size(A);
if islogical(A)
    B = false(m, n);
    for i = 1:m
        for j = 1:n
            hit = false;
            for di = -r:r
                for dj = -r:r
                    if di*di + dj*dj <= r*r
                        ii = i + di; jj = j + dj;
                        if ii >= 1 && ii <= m && jj >= 1 && jj <= n && A(ii, jj)
                            hit = true;
                        end
                    end
                end
            end
            B(i, j) = hit;
        end
    end
else
    B = zeros(size(A));
    for i = 1:m
        for j = 1:n
            v = -Inf;
            for di = -r:r
                for dj = -r:r
                    if di*di + dj*dj <= r*r
                        ii = i + di; jj = j + dj;
                        if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                            v = max(v, A(ii, jj));
                        end
                    end
                end
            end
            B(i, j) = v;
        end
    end
end
end

function r = se_radius(se)
r = 1;
if isstruct(se) && isfield(se, 'radius')
    r = round(se.radius);
end
end
