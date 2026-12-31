function B = bwskel(A)
% BWSKEL  Reduce a binary image to a one-pixel-wide skeleton.
%   B = bwskel(A) thins the 2-D binary image A with iterative Zhang-Suen
%   thinning using 8-connectivity, returning a logical image of the same
%   size. Isolated foreground pixels and one-pixel-wide lines are kept,
%   and applying bwskel to its own result is idempotent.
if nargin ~= 1
    error('Adytum:InvalidArgument', 'bwskel: A is required');
end
if ~(islogical(A) || isnumeric(A)) || isempty(A) || ndims(A) ~= 2
    error('Adytum:InvalidArgument', 'bwskel: A must be a nonempty 2-D logical or numeric array');
end
if any(~isfinite(double(A(:))))
    error('Adytum:InvalidArgument', 'bwskel: A must contain only finite values');
end
B = logical(A ~= 0);
[r, c] = size(B);
P = false(r + 2, c + 2);
P(2:r + 1, 2:c + 1) = B;
changed = true;
while changed
    changed = false;
    del = false(r + 2, c + 2);
    for i = 2:r + 1
        for j = 2:c + 1
            if P(i, j) && zs_remove(P, i, j, 1)
                del(i, j) = true;
            end
        end
    end
    if any(del(:))
        P(del) = false;
        changed = true;
    end
    del = false(r + 2, c + 2);
    for i = 2:r + 1
        for j = 2:c + 1
            if P(i, j) && zs_remove(P, i, j, 2)
                del(i, j) = true;
            end
        end
    end
    if any(del(:))
        P(del) = false;
        changed = true;
    end
end
B = P(2:r + 1, 2:c + 1);
end

function tf = zs_remove(P, i, j, step)
p2 = P(i - 1, j);
p3 = P(i - 1, j + 1);
p4 = P(i, j + 1);
p5 = P(i + 1, j + 1);
p6 = P(i + 1, j);
p7 = P(i + 1, j - 1);
p8 = P(i, j - 1);
p9 = P(i - 1, j - 1);
nb = double(p2) + double(p3) + double(p4) + double(p5) + double(p6) + double(p7) + double(p8) + double(p9);
if nb < 2 || nb > 6
    tf = false;
    return;
end
seq = [p2 p3 p4 p5 p6 p7 p8 p9];
trans = 0;
prev = p9;
for k = 1:8
    if ~prev && seq(k)
        trans = trans + 1;
    end
    prev = seq(k);
end
if trans ~= 1
    tf = false;
    return;
end
if step == 1
    tf = (~p2 || ~p4 || ~p6) && (~p4 || ~p6 || ~p8);
else
    tf = (~p2 || ~p4 || ~p8) && (~p2 || ~p6 || ~p8);
end
end
