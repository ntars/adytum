function M = readmatrix(filename, varargin)
% READMATRIX  Read a numeric matrix from a delimited text file.
%   M = readmatrix(filename) reads a comma-delimited text file into a
%   double matrix; blank lines are skipped.
%   M = readmatrix(filename, 'Delimiter', d) reads with delimiter d.
%   M = readmatrix(filename, 'NumHeaderLines', n) skips n leading lines.
%   Non-numeric entries become NaN.

delim = ',';
skip = 0;
i = 1;
while i <= numel(varargin)
  name = varargin{i};
  if ischar(name) && i < numel(varargin)
    if strcmpi(name, 'Delimiter')
      delim = varargin{i + 1};
      i = i + 2;
      continue;
    elseif strcmpi(name, 'NumHeaderLines')
      skip = varargin{i + 1};
      i = i + 2;
      continue;
    end
  end
  i = i + 1;
end

if ischar(filename) && numel(filename) >= 5 && strcmpi(filename(end-4:end), '.xlsx')
    M = xlsxread(filename);
    return;
end

fid = fopen(filename, 'r');
if fid < 0
  error('Adytum:FileNotFound', 'readmatrix: cannot open ''%s''', filename);
end

lines = {};
while true
  line = fgetl(fid);
  if ~ischar(line)
    break;
  end
  s = strtrim(line);
  if ~isempty(s) && numel(lines) >= skip
    lines{end + 1} = s;
  end
end
fclose(fid);

if isempty(lines)
  M = [];
  return;
end

parts = strsplit(lines{1}, delim);
n = numel(parts);
m = numel(lines);
M = zeros(m, n);
for r = 1:m
  parts = strsplit(lines{r}, delim);
  for c = 1:min(n, numel(parts))
    M(r, c) = str2double(strtrim(parts{c}));
  end
end
end
