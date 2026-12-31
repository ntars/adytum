function writematrix(M, filename, varargin)
% WRITEMATRIX  Write a numeric matrix to a delimited text file.
%   writematrix(M, filename) writes M as comma-separated rows.
%   writematrix(M, filename, 'Delimiter', d) uses delimiter d.
%   Values are written with full double precision (%g).

if ~isnumeric(M) && ~islogical(M)
  error('Adytum:InvalidArgument', 'writematrix: first argument must be numeric');
end
delim = ',';
i = 1;
while i <= numel(varargin)
  name = varargin{i};
  if ischar(name) && i < numel(varargin) && strcmpi(name, 'Delimiter')
    delim = char(varargin{i + 1});
    if numel(delim) == 2 && delim(1) == '\\'
      if delim(2) == 't'
        delim = sprintf('\t');
      elseif delim(2) == 'n'
        delim = sprintf('\n');
      elseif delim(2) == 'r'
        delim = sprintf('\r');
      end
    end
    i = i + 2;
  else
    i = i + 1;
  end
end

[nrows, ncols] = size(M);
if ischar(filename) && numel(filename) >= 5 && strcmpi(filename(end-4:end), '.xlsx')
    xlsxwrite(filename, M);
    return;
end

fid = fopen(filename, 'w');
if fid < 0
  error('Adytum:FileNotFound', 'writematrix: cannot open ''%s'' for writing', filename);
end
for r = 1:nrows
  row = '';
  for c = 1:ncols
    if c > 1
      row = [row delim];
    end
    row = [row sprintf('%.15g', M(r, c))];
  end
  fprintf(fid, '%s\n', row);
end
fclose(fid);
end
