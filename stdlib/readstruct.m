function s = readstruct(file, varargin)
% READSTRUCT  Read a JSON file into a struct (minimal, JSON only).
%   S = readstruct(filename) decodes the JSON file via jsondecode (objects
%   become structs). 'FileType' 'json' is accepted; XML input raises
%   Adytum:Unsupported (no XML parser in 1.x).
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
  error('Adytum:Unsupported', 'readstruct: only JSON FileType is supported');
end
txt = fileread(file);
s = jsondecode(txt);
end
