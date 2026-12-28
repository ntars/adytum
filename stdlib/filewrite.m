function filewrite(file, text)
% FILEWRITE  Write a char array to a file (overwrite).
fid = fopen(file, 'w');
if fid < 0
    error('Adytum:FileRead', 'filewrite: cannot open file');
end
fprintf(fid, '%s', text);
fclose(fid);
end
