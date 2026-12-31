function B = bwmorph(BW, op, n)
% BWMORPH  Binary morphological operations with 3x3 structuring element.
if nargin < 3 || isempty(n), n = 1; end
B = logical(BW);
for k = 1:n
    if strcmpi(op, 'dilate')
        B = morph_one(B, 1);
    elseif strcmpi(op, 'erode')
        B = morph_one(B, 0);
    elseif strcmpi(op, 'open')
        B = morph_one(morph_one(B, 0), 1);
    elseif strcmpi(op, 'close')
        B = morph_one(morph_one(B, 1), 0);
    else
        error('Adytum:Unsupported', 'bwmorph: operation not implemented');
    end
end
end

function B = morph_one(A, is_dilate)
[m, n] = size(A);
B = false(m, n);
for i = 1:m
    for j = 1:n
        if is_dilate
            v = false;
            for di = -1:1
                for dj = -1:1
                    ii = i + di; jj = j + dj;
                    if ii >= 1 && ii <= m && jj >= 1 && jj <= n && A(ii, jj)
                        v = true;
                    end
                end
            end
            B(i, j) = v;
        else
            v = true;
            for di = -1:1
                for dj = -1:1
                    ii = i + di; jj = j + dj;
                    if ii >= 1 && ii <= m && jj >= 1 && jj <= n && ~A(ii, jj)
                        v = false;
                    end
                end
            end
            B(i, j) = v;
        end
    end
end
end
