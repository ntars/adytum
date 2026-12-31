function C = imfuse(A, B)
% IMFUSE  Blend two images by averaging.
if ndims(A) ~= ndims(B)
    A = repmat(A, [1 1 3]);
    B = repmat(B, [1 1 3]);
end
C = (double(A) + double(B)) / 2;
end
