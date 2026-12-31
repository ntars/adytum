function BW = im2bw(A, level)
% IM2BW  Convert image to binary using threshold level (default 0.5).
if nargin < 2
    if islogical(A) || (max(A(:)) <= 1)
        level = 0.5;
    else
        level = 0.5 * (max(A(:)) + min(A(:)));
    end
end
BW = A > level;
end
