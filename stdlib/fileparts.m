function [folder, name, ext] = fileparts(path)
% FILEPARTS  Split a path into folder, file name and extension.
sep = strfind(path, filesep);
if isempty(sep)
    folder = '';
    base = path;
else
    last = sep(end);
    folder = path(1:last - 1);
    base = path(last + 1:numel(path));
end
dot = strfind(base, '.');
if isempty(dot)
    ext = '';
    name = base;
else
    last = dot(end);
    ext = base(last:numel(base));
    name = base(1:last - 1);
end
end
