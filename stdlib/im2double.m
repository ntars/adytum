function J = im2double(A)
% IM2DOUBLE  Convert image to double in [0,1].
cls = class(A);
if strcmp(cls, 'uint8')
    J = double(A) / 255;
elseif strcmp(cls, 'uint16')
    J = double(A) / 65535;
elseif strcmp(cls, 'logical')
    J = double(A);
else
    J = double(A);
end
end
