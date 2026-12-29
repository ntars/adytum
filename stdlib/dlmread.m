function M = dlmread(file, delim)
% DLMREAD  Read a delimited numeric text file into a matrix.
if nargin < 2
  delim = ',';
end
lines = splitlines(fileread(file));
rows = {};
for k = 1:numel(lines)
  s = strtrim(lines{k});
  if isempty(s)
    continue;
  end
  parts = strsplit(s, delim);
  v = zeros(1, numel(parts));
  for j = 1:numel(parts)
    v(j) = str2double(strtrim(parts{j}));
  end
  rows{end + 1} = v;
end
if isempty(rows)
  M = [];
  return;
end
M = zeros(numel(rows), numel(rows{1}));
for k = 1:numel(rows)
  M(k, 1:numel(rows{k})) = rows{k};
end
end
