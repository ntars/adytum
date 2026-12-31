function [T, B] = balance(A)
% BALANCE  Diagonal scaling to improve matrix conditioning.
n = size(A, 1);
T = eye(n);
B = A;
for iter = 1:10
    changed = false;
    for i = 1:n
        r = sum(abs(B(i, :))) - abs(B(i, i));
        c = sum(abs(B(:, i))) - abs(B(i, i));
        if r == 0 || c == 0
            continue;
        end
        f = 1;
        s = r + c;
        while c < r / 2
            c = c * 2; r = r / 2; f = f * 2;
        end
        while c > 2 * r
            c = c / 2; r = r * 2; f = f / 2;
        end
        if f ~= 1 && (c + r) < 0.95 * s
            B(i, :) = B(i, :) / f;
            B(:, i) = B(:, i) * f;
            T(:, i) = T(:, i) * f;
            changed = true;
        end
    end
    if ~changed
        break;
    end
end
end
