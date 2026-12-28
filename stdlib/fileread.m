function s = fileread(file)
% FILEREAD  Read the whole file into a char row vector.
fid = fopen(file, 'r');
if fid < 0
    error('Adytum:FileRead', 'fileread: cannot open file');
end
raw = fread(fid, Inf, 'uint8');
fclose(fid);
s = char(raw');
end
