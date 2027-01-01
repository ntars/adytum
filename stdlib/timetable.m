function T = timetable(t, varargin)
% TIMETABLE  Timetable struct: a time column plus data variable(s).
%   T = timetable(time, data)
%   T = timetable(time, data, 'VariableNames', {'X'})
names = {};
data_args = {};
i = 1;
while i <= numel(varargin)
    if (ischar(varargin{i}) || isstring(varargin{i})) && i < numel(varargin) && strcmpi(char(varargin{i}), 'VariableNames')
        nm = varargin{i + 1};
        if ischar(nm) || isstring(nm)
            names = {char(nm)};
        else
            names = nm;
        end
        i = i + 2;
        continue;
    end
    data_args{end + 1} = varargin{i};
    i = i + 1;
end
if nargin < 1
    T = struct('Time', [], 'Data', []);
    return;
end
nt = numel(t);
if isempty(data_args)
    v = zeros(nt, 0);
else
    cols = cell(1, numel(data_args));
    for k = 1:numel(data_args)
        col = data_args{k};
        if isnumeric(col) && isvector(col) && nt > 1
            col = col(:);
        end
        if nt == 1 && numel(col) ~= 1
            error('Adytum:DimensionMismatch', 'timetable: data must have the same number of rows as time');
        end
        if size(col, 1) ~= nt && ~(isvector(col) && numel(col) == nt)
            error('Adytum:DimensionMismatch', 'timetable: data must have the same number of rows as time');
        end
        cols{k} = col;
    end
    if numel(data_args) == 1
        v = cols{1};
    elseif all(cellfun(@isnumeric, cols))
        v = [cols{:}];
    else
        v = cols{1};
    end
end
T = struct('Time', t, 'Data', v);
if isempty(names)
    for k = 1:numel(data_args)
        names{k} = sprintf('Var%d', k);
    end
end
for k = 1:numel(names)
    if k <= numel(data_args)
        T.(char(names{k})) = cols{k};
    end
end
end
