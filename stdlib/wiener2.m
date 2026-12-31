function J = wiener2(I, wsize, noise)
% WIENER2  Adaptive Wiener noise-reduction filter (2-D local statistics).
if nargin < 2 || isempty(wsize), wsize = [3 3]; end
if numel(wsize) == 1, wsize = [wsize wsize]; end
A = double(I);
[m, n] = size(A);
mu = local_mean(A, wsize);
m2 = local_mean(A .* A, wsize);
var = max(m2 - mu .* mu, 0);
if nargin < 3 || isempty(noise)
    noise = mean(var(:));
end
J = zeros(m, n);
for i = 1:m
    for j = 1:n
        v = var(i, j);
        if v < 1e-12
            J(i, j) = mu(i, j);
        else
            gain = max(0, v - noise) / v;
            J(i, j) = mu(i, j) + gain * (A(i, j) - mu(i, j));
        end
    end
end

function M = local_mean(A, wsize)
[m, n] = size(A);
M = zeros(m, n);
ry = floor(wsize(1) / 2);
rx = floor(wsize(2) / 2);
for i = 1:m
    for j = 1:n
        s = 0; c = 0;
        for di = -ry:ry
            for dj = -rx:rx
                ii = i + di; jj = j + dj;
                if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                    s = s + A(ii, jj);
                    c = c + 1;
                end
            end
        end
        M(i, j) = s / c;
    end
end
end
end
