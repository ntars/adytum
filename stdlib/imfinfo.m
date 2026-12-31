function info = imfinfo(filename)
% IMFINFO  Basic image file metadata.
A = imread(filename);
[h, w, ch] = size(A);
if ch == 1
    ct = 'grayscale';
else
    ct = 'truecolor';
end
cls = class(A);
if strcmp(cls, 'uint8')
    bd = 8;
elseif strcmp(cls, 'uint16')
    bd = 16;
else
    bd = 8;
end
info = struct('Filename', filename, 'Width', w, 'Height', h, 'BitDepth', bd, 'ColorType', ct);
end
