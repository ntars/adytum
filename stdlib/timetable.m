function T = timetable(t, varargin)
% TIMETABLE  Minimal timetable struct: a time column plus data variable(s).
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
if isempty(data_args)
    v = zeros(numel(t), 0);
elseif numel(data_args) == 1
    v = data_args{1};
    if isnumeric(v) && isvector(v) && numel(t) > 1
        v = v(:);
    end
else
    cols = cell(1, numel(data_args));
    for k = 1:numel(data_args)
        col = data_args{k};
        if isnumeric(col) && isvector(col) && numel(t) > 1
            col = col(:);
        end
        cols{k} = col;
    end
    if all(cellfun(@isnumeric, cols))
        v = [cols{:}];
    else
        v = cols{1};
    end
end
T = struct('Time', t, 'Data', v);
for k = 1:numel(names)
    if k <= numel(data_args)
        col = data_args{k};
        if isnumeric(col) && isvector(col) && numel(t) > 1
            col = col(:);
        end
        T.(char(names{k})) = col;
    end
end
end
