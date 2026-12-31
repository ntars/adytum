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
lf = lower(filename);
if numel(lf) >= 4 && strcmp(lf(end-3:end), '.png')
    fmt = 'png';
elseif numel(lf) >= 4 && strcmp(lf(end-3:end), '.bmp')
    fmt = 'bmp';
elseif numel(lf) >= 4 && (strcmp(lf(end-3:end), '.pgm') || strcmp(lf(end-3:end), '.ppm'))
    fmt = lf(end-2:end);
elseif numel(lf) >= 4 && (strcmp(lf(end-3:end), '.jpg') || strcmp(lf(end-4:end), '.jpeg'))
    fmt = 'jpg';
else
    fmt = 'unknown';
end
d = dir(filename);
if isempty(d)
    fsize = 0;
else
    fsize = d(1).bytes;
end
info = struct('Filename', filename, 'FileSize', fsize, 'Format', fmt, ...
    'Width', w, 'Height', h, 'BitDepth', bd, 'ColorType', ct);
end
