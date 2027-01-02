function value = matfile_read(m, name)
% MATFILE_READ  Read variable NAME from the MAT file referenced by M.
src = m.Properties.Source;
name = char(name);
if exist(src, 'file') == 0
    error('Adytum:InvalidFileId', 'matfile_read: file does not exist: %s', src);
end
s = load(src, name);
if ~isfield(s, name)
    error('Adytum:UndefinedVariable', 'matfile_read: variable not found: %s', name);
end
value = s.(name);
end
