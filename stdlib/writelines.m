function writelines(S, filename)
% WRITELINES  Write a string array / cellstr / char lines to a text file.
if ~ischar(filename) && ~isstring(filename)
    error('Adytum:InvalidArgument', 'writelines: expected a file name');
end
if isstring(filename), filename = char(filename); end
fid = fopen(filename, 'w');
if fid < 0
    error('Adytum:FileNotFound', 'writelines: cannot open file for writing');
end
if ischar(S)
    if size(S, 1) > 1
        for r = 1:size(S, 1)
            fprintf(fid, '%s\n', strtrim(S(r, :)));
        end
    else
        fprintf(fid, '%s\n', S);
    end
elseif iscell(S)
    for k = 1:numel(S)
        fprintf(fid, '%s\n', S{k});
    end
elseif isstring(S)
    for k = 1:numel(S)
        fprintf(fid, '%s\n', char(S(k)));
    end
else
    error('Adytum:InvalidArgument', 'writelines: expected char, cellstr or string');
end
fclose(fid);
end
