function glcm = graycomatrix(I, varargin)
% GRAYCOMATRIX  Gray-level co-occurrence matrix of a grayscale image.
% glcm = graycomatrix(I) uses NumLevels 8, GrayLimits [min max], Offset
% [0 1] and Symmetric false. Name-value pairs 'NumLevels', 'GrayLimits',
% 'Offset', and 'Symmetric' override the defaults.
D = double(I);
if ndims(D) > 2
    error('Adytum:InvalidArgument', 'graycomatrix: expected a 2-D grayscale image');
end
[m, n] = size(D);
numLevels = 8;
low = min(D(:));
high = max(D(:));
offset = [0 1];
symmetric = false;
k = 1;
while k <= numel(varargin)
    if k + 1 > numel(varargin)
        error('Adytum:InvalidArgument', 'graycomatrix: missing value for option');
    end
    name = lower(varargin{k});
    val = varargin{k + 1};
    if strcmp(name, 'numlevels')
        numLevels = val;
    elseif strcmp(name, 'graylimits')
        low = double(val(1));
        high = double(val(2));
    elseif strcmp(name, 'offset')
        offset = double(val);
    elseif strcmp(name, 'symmetric')
        symmetric = logical(val);
    else
        error('Adytum:InvalidArgument', 'graycomatrix: unknown option');
    end
    k = k + 2;
end
if numLevels < 2 || numLevels ~= fix(numLevels)
    error('Adytum:InvalidArgument', 'graycomatrix: NumLevels must be an integer >= 2');
end
if size(offset, 2) ~= 2
    error('Adytum:InvalidArgument', 'graycomatrix: Offset must be p-by-2');
end
if high > low
    L = round((D - low) / (high - low) * (numLevels - 1)) + 1;
else
    L = ones(m, n);
end
L = min(max(L, 1), numLevels);
p = size(offset, 1);
glcm = zeros(numLevels, numLevels, p);
for o = 1:p
    dr = offset(o, 1);
    dc = offset(o, 2);
    for r = 1:m
        for c = 1:n
            rr = r + dr;
            cc = c + dc;
            if rr >= 1 && rr <= m && cc >= 1 && cc <= n
                i = L(r, c);
                j = L(rr, cc);
                glcm(i, j, o) = glcm(i, j, o) + 1;
            end
        end
    end
    if symmetric
        glcm(:, :, o) = glcm(:, :, o) + glcm(:, :, o).';
    end
end
end
