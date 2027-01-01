function s = fileread(file)
% FILEREAD  Read the whole file into a char row vector (UTF-8 decoded).
fid = fopen(file, 'r');
if fid < 0
    error('Adytum:FileRead', 'fileread: cannot open file');
end
raw = double(fread(fid, Inf, 'uint8'));
fclose(fid);
raw = raw(:)';
n = numel(raw);
units = zeros(1, n);
m = 0;
i = 1;
while i <= n
    b = raw(i);
    if b < 128
        m = m + 1; units(m) = b; i = i + 1;
    elseif b >= 192 && b < 224 && i + 1 <= n
        cp = (b - 192) * 64 + (raw(i + 1) - 128);
        m = m + 1; units(m) = cp; i = i + 2;
    elseif b >= 224 && b < 240 && i + 2 <= n
        cp = (b - 224) * 4096 + (raw(i + 1) - 128) * 64 + (raw(i + 2) - 128);
        m = m + 1; units(m) = cp; i = i + 3;
    elseif b >= 240 && b < 248 && i + 3 <= n
        cp = (b - 240) * 262144 + (raw(i + 1) - 128) * 4096 + (raw(i + 2) - 128) * 64 + (raw(i + 3) - 128);
        cp = cp - 65536;
        m = m + 1; units(m) = 55296 + floor(cp / 1024);
        m = m + 1; units(m) = 56320 + mod(cp, 1024);
        i = i + 4;
    else
        m = m + 1; units(m) = b; i = i + 1;
    end
end
if m == 0
    s = '';
else
    s = char(units(1:m));
end
end
