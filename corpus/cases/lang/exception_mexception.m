try
  error('P:id', 'msg %d', 7);
catch e
  result = [double(strcmp(class(e), 'MException')), double(strcmp(e.identifier, 'P:id')), double(strcmp(e.message, 'msg 7')), double(isprop(e, 'stack')), double(numel(e.stack) >= 1), double(strlength(getReport(e)) > 5), double(isprop(e, 'message')), double(isprop(e, 'none'))];
end
