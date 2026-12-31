function dlmwrite(filename, M, delim, r0, c0)
% DLMWRITE  Write a numeric matrix with a delimiter.
if nargin < 3 || isempty(delim), delim = ','; end
if nargin < 4, r0 = 0; end
if nargin < 5, c0 = 0; end
fid = fopen(filename, 'w');
if fid < 0
    error('Adytum:FileNotFound', 'dlmwrite: cannot open file for writing');
end
for k = 1:r0
    fprintf(fid, '\n');
end
for i = 1:size(M, 1)
    for k = 1:c0
        fprintf(fid, '%s', delim);
    end
    for j = 1:size(M, 2)
        if j > 1, fprintf(fid, '%s', delim); end
        fprintf(fid, '%g', M(i, j));
    end
    fprintf(fid, '\n');
end
fclose(fid);
end
