function M = readmatrix(filename, varargin)
% READMATRIX  Read a numeric matrix from a delimited text or .xlsx file.
%   Auto-detects a text header row, supports Delimiter, NumHeaderLines and
%   Range ([r1 c1 r2 c2]); non-numeric entries become NaN.
delim = ',';
delim_given = false;
skip = 0;
has_range = false;
range = [];
i = 1;
while i <= numel(varargin)
  if (ischar(varargin{i}) || isstring(varargin{i})) && i < numel(varargin)
    key = lower(char(varargin{i}));
    if strcmp(key, 'delimiter')
      delim = char(varargin{i + 1});
      delim_given = true;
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
      continue;
    elseif strcmp(key, 'numheaderlines')
      skip = varargin{i + 1};
      i = i + 2;
      continue;
    elseif strcmp(key, 'range')
      range = varargin{i + 1};
      has_range = true;
      i = i + 2;
      continue;
    end
  end
  i = i + 1;
end
fname = char(filename);
if numel(fname) >= 5 && strcmpi(fname(end-4:end), '.xlsx')
    M = xlsxread(fname);
    if iscell(M)
        MC = M;
        [nr, nc] = size(MC);
        % Drop a text header row.
        start = 1;
        if nr > 1
            alltext = true;
            for c = 1:nc
                if ~(ischar(MC{1, c}) || isstring(MC{1, c}))
                    alltext = false;
                    break;
                end
            end
            if alltext
                start = 2;
            end
        end
        nrows = nr - start + 1;
        if nrows < 0
            nrows = 0;
        end
        M = NaN(nrows, nc);
        for r = 1:nrows
            for c = 1:nc
                v = MC{r + start - 1, c};
                if isnumeric(v) || islogical(v)
                    M(r, c) = double(v);
                end
            end
        end
        if nrows == 0
            M = [];
        end
    end
    if ~isempty(M)
        % Automatic header-row and text-column detection: writetable writes
        % the variable-name row and non-numeric columns as empty/NaN cells.
        if size(M, 1) > 1 && all(isnan(M(1, :)))
            M = M(2:end, :);
        end
        if size(M, 2) > 1
            keep = false(1, size(M, 2));
            for c = 1:size(M, 2)
                keep(c) = any(~isnan(M(:, c)));
            end
            if any(keep)
                M = M(:, keep);
            end
        end
    end
    return;
end
fid = fopen(fname, 'r');
if fid < 0
  error('Adytum:FileNotFound', 'readmatrix: cannot open ''%s''', fname);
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
if skip > 0
  if skip >= numel(lines)
    lines = {};
  else
    lines = lines(skip + 1:end);
  end
end
if isempty(lines)
  M = [];
  return;
end
if ~delim_given
  line1 = lines{1};
  nt = numel(strfind(line1, sprintf('\t')));
  ns = numel(strfind(line1, ';'));
  nc = numel(strfind(line1, ','));
  if nt > 0 && nt >= ns && nt >= nc
    delim = sprintf('\t');
  elseif ns > 0 && ns >= nc
    delim = ';';
  else
    delim = ',';
  end
end
if skip == 0 && numel(lines) > 1
  first_parts = strsplit(lines{1}, delim);
  has_text = false;
  for k = 1:numel(first_parts)
    if isnan(str2double(strtrim(first_parts{k})))
      has_text = true;
      break;
    end
  end
  if has_text
    lines = lines(2:end);
  end
end
m = numel(lines);
parts = strsplit(lines{1}, delim);
n = numel(parts);
M = zeros(m, n);
for r = 1:m
  parts = strsplit(lines{r}, delim);
  for c = 1:min(n, numel(parts))
    tok = strtrim(parts{c});
    if isempty(tok)
      M(r, c) = NaN;
    else
      M(r, c) = str2double(tok);
    end
  end
end
if has_range && isnumeric(range) && numel(range) >= 4
  r1 = max(1, round(range(1)));
  c1 = max(1, round(range(2)));
  r2 = min(m, round(range(3)));
  c2 = min(n, round(range(4)));
  if r1 <= r2 && c1 <= c2
    M = M(r1:r2, c1:c2);
  else
    M = [];
  end
end
end
