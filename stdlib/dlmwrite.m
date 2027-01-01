function dlmwrite(filename, M, varargin)
% DLMWRITE  Write a numeric matrix with a delimiter and optional offsets.
delim = ',';
precision = '%g';
r0 = 0;
c0 = 0;
i = 1;
while i <= numel(varargin)
    a = varargin{i};
    if (ischar(a) || isstring(a)) && i < numel(varargin)
        key = lower(char(a));
        if strcmp(key, 'delimiter')
            delim = char(varargin{i + 1});
            i = i + 2;
            continue;
        elseif strcmp(key, 'roffset')
            r0 = double(varargin{i + 1});
            i = i + 2;
            continue;
        elseif strcmp(key, 'coffset')
            c0 = double(varargin{i + 1});
            i = i + 2;
            continue;
        elseif strcmp(key, 'precision')
            precision = char(varargin{i + 1});
            i = i + 2;
            continue;
        end
    end
    if i == 1 && (ischar(a) || isstring(a))
        delim = char(a);
    elseif i == 2 && isnumeric(a)
        r0 = double(a);
    elseif i == 3 && isnumeric(a)
        c0 = double(a);
    end
    i = i + 1;
end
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
        fprintf(fid, precision, M(i, j));
    end
    fprintf(fid, '\n');
end
fclose(fid);
end
