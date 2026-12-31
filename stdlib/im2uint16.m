function J = im2uint16(A)
% IM2UINT16  Convert image to uint16.
cls = class(A);
if strcmp(cls, 'double') || strcmp(cls, 'single')
    B = min(max(A, 0), 1) * 65535;
    J = uint16(round(B));
else
    J = uint16(A);
end
end
