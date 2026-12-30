function writestruct(S, file, varargin)
% WRITESTRUCT  Write a struct (or JSON-able value) to a JSON file.
%   writestruct(S, filename) serializes S with jsonencode and writes the
%   text to filename. 'FileType' 'json' is accepted; other types raise
%   Adytum:Unsupported.
filetype = 'json';
i = 1;
while i <= numel(varargin)
  if i + 1 <= numel(varargin) && ischar(varargin{i}) && strcmpi(varargin{i}, 'FileType')
    filetype = varargin{i + 1};
    i = i + 2;
    continue;
  end
  i = i + 1;
end
if ~strcmpi(filetype, 'json')
  error('Adytum:Unsupported', 'writestruct: only JSON FileType is supported');
end
txt = jsonencode(S);
fid = fopen(file, 'w');
if fid < 0
  error('Adytum:FileWrite', 'writestruct: cannot open file for writing');
end
fprintf(fid, '%s', txt);
fclose(fid);
end
