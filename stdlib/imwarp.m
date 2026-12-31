function B = imwarp(A, tform, varargin)
% IMWARP  Nearest-neighbour affine image warp.
%   tform: 3x3 affine matrix (or struct with field T/Transform), or an object
%   with property T. Output has the same size as A.
M = [];
if isnumeric(tform) && isequal(size(tform), [3 3])
    M = tform;
elseif isstruct(tform)
    if isfield(tform, 'T')
        M = tform.T;
    elseif isfield(tform, 'Transform')
        M = tform.Transform;
    end
else
    try
        M = tform.T;
    catch
        M = [];
    end
end
if isempty(M) || ~isequal(size(M), [3 3])
    error('Adytum:InvalidArgument', 'imwarp: expected a 3x3 affine transform');
end
[h, w] = size(A);
Minv = inv(M);
B = zeros(h, w);
for r = 1:h
    for c = 1:w
        p = Minv * [c; r; 1];
        x = round(p(1));
        y = round(p(2));
        if x >= 1 && x <= w && y >= 1 && y <= h
            B(r, c) = A(y, x);
        end
    end
end
end
