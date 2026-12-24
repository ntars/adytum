function T = readtable(filename, varargin)
% READTABLE  Read a delimited text file into a table.
%   T = readtable(filename) reads a CSV file. If the first row contains
%   non-numeric entries it is used as variable names, otherwise the
%   columns are named Var1, Var2, ...
%   T = readtable(filename, 'Delimiter', d) uses delimiter d.
%   T = readtable(filename, 'ReadVariableNames', false) always names the
%   columns Var1..VarN.
%   Numeric columns become double column vectors; other columns become
%   cell arrays of char.

delim = ',';
use_header = true;
i = 1;
while i <= numel(varargin)
  name = varargin{i};
  if ischar(name) && i < numel(varargin)
    if strcmpi(name, 'Delimiter')
      delim = varargin{i + 1};
      i = i + 2;
      continue;
    elseif strcmpi(name, 'ReadVariableNames')
      use_header = varargin{i + 1};
      i = i + 2;
      continue;
    end
  end
  i = i + 1;
end

fid = fopen(filename, 'r');
if fid < 0
  error('Adytum:FileNotFound', 'readtable: cannot open file');
end
lines = {};
while true
  line = fgetl(fid);
  if ~ischar(line)
    break;
  end
  s = strtrim(line);
  if ~isempty(s)
    lines{end + 1} = s;
  end
end
fclose(fid);

if isempty(lines)
  T = table();
  return;
end

head = strsplit(lines{1}, delim);
n = numel(head);
start = 1;
if use_header
  has_text = false;
  for j = 1:n
    v = str2double(strtrim(head{j}));
    if isnan(v)
      ls = lower(strtrim(head{j}));
      if ~(strcmp(ls, 'nan') || isempty(ls))
        has_text = true;
      end
    end
  end
  if has_text
    start = 2;
  end
end

if start == 2
  names = head;
else
  names = cell(1, n);
  for j = 1:n
    names{j} = sprintf('Var%d', j);
  end
end

m = numel(lines) - (start - 1);
data = cell(m, n);
for r = 1:m
  parts = strsplit(lines{r + start - 1}, delim);
  for c = 1:min(n, numel(parts))
    data{r, c} = strtrim(parts{c});
  end
  for c = (numel(parts) + 1):n
    data{r, c} = '';
  end
end

args = {};
for c = 1:n
  numeric_col = true;
  for r = 1:m
    s = data{r, c};
    v = str2double(s);
    if isnan(v)
      ls = lower(s);
      if ~(strcmp(ls, 'nan') || strcmp(ls, 'na') || isempty(ls))
        numeric_col = false;
      end
    end
  end
  if numeric_col
    col = zeros(m, 1);
    for r = 1:m
      col(r) = str2double(data{r, c});
    end
  else
    col = cell(m, 1);
    for r = 1:m
      col{r} = data{r, c};
    end
  end
  args{end + 1} = names{c};
  args{end + 1} = col;
end
T = table(args{:});
end
