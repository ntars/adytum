function out = imresize(img, arg, method)
% IMRESIZE  Resize image by scale factor or [rows cols] (nearest/bilinear).
if nargin < 2 || isempty(arg), arg = 0.5; end
if nargin < 3 || isempty(method), method = 'nearest'; end
[m, n, ch] = size(img);
if numel(arg) == 2
    m2 = max(1, round(arg(1)));
    n2 = max(1, round(arg(2)));
else
    m2 = max(1, round(m * arg));
    n2 = max(1, round(n * arg));
end
if numel(size(img)) == 2
    outd = resample2(double(img), m, n, m2, n2, method);
else
    outd = zeros(m2, n2, ch);
    for k = 1:ch
        outd(:, :, k) = resample2(double(img(:, :, k)), m, n, m2, n2, method);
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

function out = resample2(A, m, n, m2, n2, method)
out = zeros(m2, n2);
bil = strcmpi(method, 'bilinear') || strcmpi(method, 'linear');
for i = 1:m2
    for j = 1:n2
        if bil
            ri = ((i - 0.5) * m / m2) + 0.5;
            cj = ((j - 0.5) * n / n2) + 0.5;
            ri = min(max(ri, 1), m);
            cj = min(max(cj, 1), n);
            r0 = floor(ri); c0 = floor(cj);
            r1 = min(r0 + 1, m); c1 = min(c0 + 1, n);
            fr = ri - r0; fc = cj - c0;
            v = (1 - fr) * ((1 - fc) * A(r0, c0) + fc * A(r0, c1)) ...
                + fr * ((1 - fc) * A(r1, c0) + fc * A(r1, c1));
            out(i, j) = v;
        else
            ri = round(((i - 0.5) * m / m2) + 0.5);
            cj = round(((j - 0.5) * n / n2) + 0.5);
            ri = min(max(ri, 1), m);
            cj = min(max(cj, 1), n);
            out(i, j) = A(ri, cj);
        end
    end
end
end
