function oracle_case(case_file, out_file)
% Runs one Track T case on GNU Octave and writes its golden JSON.
% Protocol: the case file is a script that assigns a variable named
% `result` (or raises an error).
  addpath(fileparts(mfilename('fullpath')));
  doc = struct('schema', 'adytum.oracle.golden/v1', 'case', case_file, ...
               'oracle', struct('name', 'octave', 'version', OCTAVE_VERSION), ...
               'error', [], 'class', '', 'size', [], 'value', struct('kind', 'none'));
  try
    eval(fileread(case_file));   % run in a clean workspace
    v = result;
    doc.class = class(v);
    doc.size = size(v);
    doc.value = oracle_dump(v);
  catch err
    id = err.identifier;
    if isempty(id)
      id = 'Octave:error';
    end
    doc.error = struct('identifier', id, 'message', err.message);
  end
  fid = fopen(out_file, 'w');
  fputs(fid, jsonencode(doc));
  fclose(fid);
end
