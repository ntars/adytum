function C = readcell(file, varargin)
% READCELL  Read an .xlsx spreadsheet or CSV text file into a cell array.
if ~ischar(file)
    error('Adytum:InvalidArgument', 'readcell: expected a file name');
end
lf = lower(file);
if numel(lf) >= 5 && (strcmp(lf(end-3:end), '.xls') || strcmp(lf(end-4:end), '.xlsx') || numel(lf) >= 5 && strcmp(lf(end-4:end), '.xlsx'))
    M = xlsxread(file, varargin{:});
    if iscell(M)
        C = M;
    else
        C = num2cell(M);
    end
    return;
end
T = readtable(file, 'ReadVariableNames', false);
names = T.Properties.VariableNames;
nr = height(T);
nc = numel(names);
C = cell(nr, nc);
for c = 1:nc
    col = T.(names{c});
    if iscell(col)
        for r = 1:nr
            C{r, c} = col{r};
        end
    else
        for r = 1:nr
            C{r, c} = col(r);
        end
    end
end
end
