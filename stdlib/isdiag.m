function tf = isdiag(A)
% ISDIAG  True when all off-diagonal elements of A are zero.
if isvector(A)
    tf = 1;
    return;
end
[nr, nc] = size(A);
tf = 1;
for r = 1:nr
    for c = 1:nc
        if r ~= c && A(r, c) ~= 0
            tf = 0;
            return;
        end
    end
end
end
