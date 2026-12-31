function [D, idx] = bwdist(BW, method)
% BWDIST  Distance transform of a binary image.
% D = bwdist(BW) returns the Euclidean distance to the nearest nonzero
% pixel; method may be 'euclidean' (default), 'cityblock', or 'chessboard'.
% [D, idx] = bwdist(...) also returns the linear index of the nearest
% nonzero pixel.
if nargin < 2 || isempty(method)
    method = 'euclidean';
end
B = logical(BW);
if ndims(B) > 2
    error('Adytum:InvalidArgument', 'bwdist: expected a 2-D binary image');
end
[m, n] = size(B);
D = Inf(m, n);
idx = zeros(m, n);
if ~any(B(:))
    return;
end
meth = lower(method);
if strcmp(meth, 'euclidean')
    F = Inf(m, n);
    S = zeros(m, n);
    for j = 1:n
        last = 0;
        for i = 1:m
            if B(i, j)
                last = i;
            end
            if last > 0
                F(i, j) = (i - last)^2;
                S(i, j) = last;
            end
        end
        last = 0;
        for i = m:-1:1
            if B(i, j)
                last = i;
            end
            if last > 0
                d2 = (last - i)^2;
                if d2 < F(i, j)
                    F(i, j) = d2;
                    S(i, j) = last;
                end
            end
        end
    end
    D2 = Inf(m, n);
    C = zeros(m, n);
    for i = 1:m
        [drow, prow] = edt1d(F(i, :));
        D2(i, :) = drow;
        C(i, :) = prow;
    end
    D = sqrt(D2);
    for j = 1:n
        for i = 1:m
            p = C(i, j);
            if p > 0
                idx(i, j) = S(i, p) + (p - 1) * m;
            end
        end
    end
elseif strcmp(meth, 'cityblock')
    for i = 1:m
        for j = 1:n
            if B(i, j)
                D(i, j) = 0;
                idx(i, j) = i + (j - 1) * m;
            else
                v = D(i, j);
                best = idx(i, j);
                if i > 1 && D(i - 1, j) + 1 < v
                    v = D(i - 1, j) + 1;
                    best = idx(i - 1, j);
                end
                if j > 1 && D(i, j - 1) + 1 < v
                    v = D(i, j - 1) + 1;
                    best = idx(i, j - 1);
                end
                D(i, j) = v;
                idx(i, j) = best;
            end
        end
    end
    for i = m:-1:1
        for j = n:-1:1
            if B(i, j)
                continue;
            end
            v = D(i, j);
            best = idx(i, j);
            if i < m && D(i + 1, j) + 1 < v
                v = D(i + 1, j) + 1;
                best = idx(i + 1, j);
            end
            if j < n && D(i, j + 1) + 1 < v
                v = D(i, j + 1) + 1;
                best = idx(i, j + 1);
            end
            D(i, j) = v;
            idx(i, j) = best;
        end
    end
elseif strcmp(meth, 'chessboard')
    for i = 1:m
        for j = 1:n
            if B(i, j)
                D(i, j) = 0;
                idx(i, j) = i + (j - 1) * m;
            else
                v = D(i, j);
                best = idx(i, j);
                for di = -1:0
                    for dj = -1:1
                        if di == 0 && dj == 0
                            continue;
                        end
                        if di == 0 && dj > 0
                            continue;
                        end
                        ii = i + di;
                        jj = j + dj;
                        if ii >= 1 && jj >= 1 && jj <= n && D(ii, jj) + 1 < v
                            v = D(ii, jj) + 1;
                            best = idx(ii, jj);
                        end
                    end
                end
                D(i, j) = v;
                idx(i, j) = best;
            end
        end
    end
    for i = m:-1:1
        for j = n:-1:1
            if B(i, j)
                continue;
            end
            v = D(i, j);
            best = idx(i, j);
            for di = 0:1
                for dj = -1:1
                    if di == 0 && dj < 0
                        continue;
                    end
                    ii = i + di;
                    jj = j + dj;
                    if ii <= m && jj >= 1 && jj <= n && D(ii, jj) + 1 < v
                        v = D(ii, jj) + 1;
                        best = idx(ii, jj);
                    end
                end
            end
            D(i, j) = v;
            idx(i, j) = best;
        end
    end
else
    error('Adytum:InvalidArgument', 'bwdist: unknown distance method');
end
if nargout < 2
    clear idx;
end
end

function [d, arg] = edt1d(f)
n = numel(f);
d = Inf(1, n);
arg = zeros(1, n);
v = zeros(1, n);
z = zeros(1, n + 1);
k = 0;
for q = 1:n
    if ~isfinite(f(q))
        continue;
    end
    if k == 0
        k = 1;
        v(1) = q;
        z(1) = -Inf;
        z(2) = Inf;
    else
        s = ((f(q) + q^2) - (f(v(k)) + v(k)^2)) / (2 * q - 2 * v(k));
        while k > 1 && s <= z(k)
            k = k - 1;
            s = ((f(q) + q^2) - (f(v(k)) + v(k)^2)) / (2 * q - 2 * v(k));
        end
        k = k + 1;
        v(k) = q;
        z(k) = s;
        z(k + 1) = Inf;
    end
end
if k == 0
    return;
end
kk = 1;
for q = 1:n
    while z(kk + 1) < q
        kk = kk + 1;
    end
    p = v(kk);
    d(q) = (q - p)^2 + f(p);
    arg(q) = p;
end
end
