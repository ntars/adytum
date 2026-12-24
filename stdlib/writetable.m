function writetable(T, filename, varargin)
% WRITETABLE  Write a table to a delimited text file (header row + data).
%   writetable(T, filename) writes comma-separated values with the table
%   variable names as the first row.
%   writetable(T, filename, 'Delimiter', d) uses delimiter d.
%   Numeric values are written with %g, char data as-is.

if ~istable(T)
  error('Adytum:InvalidArgument', 'writetable: first argument must be a table');
end
delim = ',';
i = 1;
while i <= numel(varargin)
  name = varargin{i};
  if ischar(name) && i < numel(varargin) && strcmpi(name, 'Delimiter')
    delim = varargin{i + 1};
    i = i + 2;
  else
    i = i + 1;
  end
end

names = fieldnames(T);
n = numel(names);
m = size(T, 1);
fid = fopen(filename, 'w');
if fid < 0
  error('Adytum:FileNotFound', 'writetable: cannot open file for writing');
end

head = '';
for c = 1:n
  if c > 1
    head = [head delim];
  end
  head = [head names{c}];
end
fprintf(fid, '%s\n', head);

for r = 1:m
  row = '';
  for c = 1:n
    if c > 1
      row = [row delim];
    end
    col = T.(names{c});
    if iscell(col)
      v = col{r};
    else
      v = col(r);
    end
    if ischar(v)
      txt = v;
    elseif isnumeric(v) || islogical(v)
      txt = sprintf('%.15g', v);
    else
      txt = '';
    end
    row = [row txt];
  end
  fprintf(fid, '%s\n', row);
end
fclose(fid);
end
