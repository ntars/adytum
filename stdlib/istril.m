function tf = istril(A)
% ISTRIL  True when A is lower triangular (no nonzero above the diagonal).
[nr, nc] = size(A);
tf = 1;
for r = 1:nr
    for c = 1:nc
        if r < c && A(r, c) ~= 0
            tf = 0;
            return;
        end
    end
end
end
