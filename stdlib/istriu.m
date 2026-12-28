function tf = istriu(A)
% ISTRUI  True when A is upper triangular (no nonzero below the diagonal).
[nr, nc] = size(A);
tf = 1;
for r = 1:nr
    for c = 1:nc
        if r > c && A(r, c) ~= 0
            tf = 0;
            return;
        end
    end
end
end
