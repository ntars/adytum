function J = im2uint8(A)
% IM2UINT8  Convert image to uint8.
cls = class(A);
if strcmp(cls, 'double') || strcmp(cls, 'single')
    B = min(max(A, 0), 1) * 255;
    J = uint8(round(B));
else
    J = uint8(A);
end
end
