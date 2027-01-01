function out = imrotate(img, ang, method, bbox)
% IMROTATE  Rotate image by ang degrees (nearest or bilinear, same size).
if nargin < 3 || isempty(method), method = 'nearest'; end
if nargin < 4 || isempty(bbox), bbox = 'loose'; end
[m, n, ch] = size(img);
a = ang * pi / 180;
ca = cos(a); sa = sin(a);
cy = (m + 1) / 2; cx = (n + 1) / 2;
bil = strcmpi(method, 'bilinear') || strcmpi(method, 'linear');
if numel(size(img)) == 2
    outd = rotate2(double(img), m, n, ca, sa, cy, cx, bil);
else
    outd = zeros(m, n, ch);
    for k = 1:ch
        outd(:, :, k) = rotate2(double(img(:, :, k)), m, n, ca, sa, cy, cx, bil);
    end
end
if islogical(img)
    out = logical(outd);
elseif isa(img, 'uint8')
    out = uint8(round(outd));
elseif isa(img, 'uint16')
    out = uint16(round(outd));
elseif isa(img, 'int16')
    out = int16(round(outd));
elseif isa(img, 'single')
    out = single(outd);
else
    out = outd;
end
end

function out = rotate2(A, m, n, ca, sa, cy, cx, bil)
out = zeros(m, n);
for i = 1:m
    for j = 1:n
        dy = i - cy; dx = j - cx;
        ii = dy * ca + dx * sa + cy;
        jj = -dy * sa + dx * ca + cx;
        if bil
            if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                i0 = floor(ii); j0 = floor(jj);
                i1 = min(i0 + 1, m); j1 = min(j0 + 1, n);
                fi = ii - i0; fj = jj - j0;
                out(i, j) = (1-fi)*((1-fj)*A(i0,j0)+fj*A(i0,j1)) + fi*((1-fj)*A(i1,j0)+fj*A(i1,j1));
            end
        else
            ii = round(ii); jj = round(jj);
            if ii >= 1 && ii <= m && jj >= 1 && jj <= n
                out(i, j) = A(ii, jj);
            end
        end
    end
end
end
