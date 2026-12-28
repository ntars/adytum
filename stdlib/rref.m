function [R, piv] = rref(A)
% RREF  Reduced row echelon form and pivot columns.
[m, n] = size(A);
R = A;
piv = [];
r = 1;
for c = 1:n
    if r > m
        break;
    end
    p = 0;
    for i = r:m
        if abs(R(i, c)) > 1e-12
            p = i;
            break;
        end
    end
    if p == 0
        continue;
    end
    if p ~= r
        tmp = R(r, :);
        R(r, :) = R(p, :);
        R(p, :) = tmp;
    end
    R(r, :) = R(r, :) / R(r, c);
    for i = 1:m
        if i ~= r
            R(i, :) = R(i, :) - R(i, c) * R(r, :);
        end
    end
    piv = [piv, c];
    r = r + 1;
end
end
