function [h, M] = montage(varargin)
% MONTAGE  Display multiple images as a rectangular tiled montage.
%   H = MONTAGE(I1, I2, ..., IN) tiles 2-D grayscale or 3-D RGB images
%   (numeric/logical arrays) into a grid and displays the composed image
%   in a headless figure, returning the image handle. MONTAGE(FILES) or
%   MONTAGE({I1, I2, ...}) accepts filenames or a cell array of images
%   and/or filenames. All images are placed top-left aligned in tiles of
%   the maximum image height and width; smaller images are padded with
%   the background color. Mixed grayscale/RGB input promotes grayscale
%   tiles to RGB. Name-value options: 'Size' ([rows cols], default
%   ceil(sqrt(N)) columns), 'BorderSize' (nonnegative integer pixels
%   between tiles, default 0) and 'BackgroundColor' (scalar, or 1-by-3
%   RGB vector for RGB output; default 0). [H, M] = MONTAGE(...) also
%   returns the composed tiled matrix M.
if nargin < 1
    error('Adytum:InvalidArgument', 'montage: at least one image is required');
end
specs = {};
opts = {};
i = 1;
while i <= nargin
    a = varargin{i};
    if (ischar(a) || isstring(a)) && is_opt_name(char(a))
        opts = varargin(i:end);
        break;
    end
    if iscell(a)
        for k = 1:numel(a)
            specs{end + 1} = a{k};
        end
    elseif ischar(a) || isstring(a)
        specs{end + 1} = char(a);
    elseif isnumeric(a) || islogical(a)
        specs{end + 1} = a;
    else
        error('Adytum:InvalidArgument', 'montage: inputs must be images, filenames or a cell array');
    end
    i = i + 1;
end
if isempty(specs)
    error('Adytum:InvalidArgument', 'montage: no images supplied');
end
szopt = [];
border = 0;
bg = 0;
k = 1;
while k <= numel(opts)
    if ~(ischar(opts{k}) || isstring(opts{k}))
        error('Adytum:InvalidArgument', 'montage: options must be name-value pairs');
    end
    if k + 1 > numel(opts)
        error('Adytum:InvalidArgument', 'montage: option value missing');
    end
    name = lower(char(opts{k}));
    val = opts{k + 1};
    if strcmp(name, 'size')
        if ~isnumeric(val) || numel(val) ~= 2 || any(~isreal(val)) || any(val < 1) || any(val ~= floor(val))
            error('Adytum:InvalidArgument', 'montage: Size must be two positive integers');
        end
        szopt = double(val(:).');
    elseif strcmp(name, 'bordersize')
        if ~isnumeric(val) || numel(val) ~= 1 || ~isreal(val) || val < 0 || val ~= floor(val)
            error('Adytum:InvalidArgument', 'montage: BorderSize must be a nonnegative integer');
        end
        border = double(val);
    elseif strcmp(name, 'backgroundcolor')
        if ~isnumeric(val) || ~isreal(val) || ~(numel(val) == 1 || numel(val) == 3) || any(~isfinite(val))
            error('Adytum:InvalidArgument', 'montage: BackgroundColor must be a scalar or 1-by-3 vector');
        end
        bg = double(val(:).');
    else
        error('Adytum:InvalidArgument', 'montage: unknown option');
    end
    k = k + 2;
end
imgs = cell(1, numel(specs));
for k = 1:numel(specs)
    s = specs{k};
    if ischar(s) || isstring(s)
        imgs{k} = imread(char(s));
    elseif isnumeric(s) || islogical(s)
        imgs{k} = s;
    else
        error('Adytum:InvalidArgument', 'montage: cell elements must be images or filenames');
    end
end
nimg = numel(imgs);
cls = class(imgs{1});
any_rgb = false;
for k = 1:nimg
    I = imgs{k};
    if ~strcmp(class(I), cls)
        error('Adytum:InvalidArgument', 'montage: all images must have the same class');
    end
    if ndims(I) == 3
        if size(I, 3) ~= 3
            error('Adytum:InvalidArgument', 'montage: RGB images must have three channels');
        end
        any_rgb = true;
    elseif ndims(I) ~= 2
        error('Adytum:InvalidArgument', 'montage: images must be 2-D or 3-D RGB arrays');
    end
end
tileH = 0;
tileW = 0;
for k = 1:nimg
    I = imgs{k};
    tileH = max(tileH, size(I, 1));
    tileW = max(tileW, size(I, 2));
end
if isempty(szopt)
    ncols = ceil(sqrt(nimg));
    nrows = ceil(nimg / ncols);
else
    nrows = szopt(1);
    ncols = szopt(2);
    if nrows * ncols < nimg
        error('Adytum:InvalidArgument', 'montage: Size has fewer tiles than images');
    end
end
Ht = nrows * tileH + (nrows - 1) * border;
Wt = ncols * tileW + (ncols - 1) * border;
if any_rgb
    M = zeros(Ht, Wt, 3);
    if numel(bg) == 1
        bgv = [bg bg bg];
    else
        bgv = bg;
    end
    for ch = 1:3
        M(:, :, ch) = bgv(ch);
    end
else
    if numel(bg) ~= 1
        error('Adytum:InvalidArgument', 'montage: BackgroundColor must be scalar for grayscale images');
    end
    M = bg * ones(Ht, Wt);
end
for k = 1:nimg
    ti = floor((k - 1) / ncols) + 1;
    tj = mod(k - 1, ncols) + 1;
    top = (ti - 1) * (tileH + border) + 1;
    left = (tj - 1) * (tileW + border) + 1;
    I = double(imgs{k});
    hh = size(I, 1);
    ww = size(I, 2);
    if any_rgb
        if ndims(I) == 2
            for ch = 1:3
                M(top:top + hh - 1, left:left + ww - 1, ch) = I.';
            end
        else
            for ch = 1:3
                M(top:top + hh - 1, left:left + ww - 1, ch) = I(:, :, ch).';
            end
        end
    else
        M(top:top + hh - 1, left:left + ww - 1) = I;
    end
end
M = cast_class(M, cls);
h = imagesc(M);
end

function tf = is_opt_name(name)
ln = lower(name);
tf = strcmp(ln, 'size') || strcmp(ln, 'bordersize') || strcmp(ln, 'backgroundcolor');
end

function M = cast_class(M, cls)
if strcmp(cls, 'uint8')
    M = uint8(M);
elseif strcmp(cls, 'uint16')
    M = uint16(M);
elseif strcmp(cls, 'int16')
    M = int16(M);
elseif strcmp(cls, 'single')
    M = single(M);
elseif strcmp(cls, 'logical')
    M = logical(M);
else
    M = double(M);
end
end
