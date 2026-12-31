function B = ordfilt2(A, order, domain)
% ORDFILT2  2-D order-statistic filtering.
if nargin < 3 || isempty(domain), domain = ones(3, 3); end
[m, n] = size(A);
[dm, dn] = size(domain);
ry = floor(dm / 2); rx = floor(dn / 2);
B = zeros(m, n);
for i = 1:m
    for j = 1:n
        vals = [];
        for di = -ry:ry
            for dj = -rx:rx
                if domain(di + ry + 1, dj + rx + 1) ~= 0
                    ii = i + di; jj = j + dj;
                    if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                        vals(end + 1) = A(ii, jj);
                    end
                end
            end
        end
        vals = sort(vals);
        k = min(max(1, order), numel(vals));
        B(i, j) = vals(k);
    end
end
end
