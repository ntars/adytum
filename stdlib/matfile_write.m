function matfile_write(m, name, value)
% MATFILE_WRITE  Store variable VALUE under NAME in the MAT file of M.
src = m.Properties.Source;
eval(sprintf('%s = value;', name));
if exist(src, 'file') > 0
    eval(sprintf('save(''%s'',''%s'',''-append'');', src, name));
else
    eval(sprintf('save(''%s'',''%s'');', src, name));
end
end
