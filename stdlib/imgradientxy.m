function [Gx, Gy] = imgradientxy(A)
% IMGRADIENTXY  Image gradients via central differences.
[m, n] = size(A);
A = double(A);
Gx = zeros(m, n);
Gy = zeros(m, n);
for i = 1:m
    for j = 1:n
        if j == 1
            Gx(i, j) = A(i, min(j + 1, n)) - A(i, j);
        elseif j == n
            Gx(i, j) = A(i, j) - A(i, max(j - 1, 1));
        else
            Gx(i, j) = (A(i, j + 1) - A(i, j - 1)) / 2;
        end
        if i == 1
            Gy(i, j) = A(min(i + 1, m), j) - A(i, j);
        elseif i == m
            Gy(i, j) = A(i, j) - A(max(i - 1, 1), j);
        else
            Gy(i, j) = (A(i + 1, j) - A(i - 1, j)) / 2;
        end
    end
end
end
