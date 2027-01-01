function h = stackedplot(varargin)
% STACKEDPLOT  Stacked line plots with a shared x-axis (headless).
%   H = STACKEDPLOT(Y) plots each column of the numeric matrix Y in its own
%   stacked axes against 1:size(Y,1).  H = STACKEDPLOT(X, Y1, Y2, ...) plots
%   one or more response vectors/matrices against the vector X.
%   STACKEDPLOT(T) accepts a timetable (using Time and its data variables)
%   or table (using table2array), and STACKEDPLOT({Y1,Y2,...}) accepts a
%   cell array of equal-length vectors.  Options: 'Labels', {'a','b',...}
%   and 'Title', 'text'.  H is a struct with Type 'stackedplot', XData,
%   YData, Labels, Title, NumAxes, Axes and Figure.
data_args = {};
labels_opt = [];
title_txt = '';
pos = 1;
while pos <= numel(varargin)
    v = varargin{pos};
    if ischar(v) || isstring(v)
        key = lower(char(v));
        if ~(strcmp(key, 'labels') || strcmp(key, 'title'))
            error('Adytum:InvalidArgument', 'stackedplot: unknown option ''%s''', char(v));
        end
        if pos + 1 > numel(varargin)
            error('Adytum:InvalidArgument', 'stackedplot: option value missing');
        end
        val = varargin{pos + 1};
        if strcmp(key, 'labels')
            labels_opt = val;
        else
            if ~(ischar(val) || isstring(val))
                error('Adytum:InvalidArgument', 'stackedplot: Title must be text');
            end
            title_txt = char(val);
        end
        pos = pos + 2;
    else
        data_args{end + 1} = v;
        pos = pos + 1;
    end
end
if isempty(data_args)
    error('Adytum:InvalidArgument', 'stackedplot: expected data');
end
default_labels = {};
if numel(data_args) == 1
    a = data_args{1};
    if istimetable(a)
        x = double(a.Time(:));
        n = numel(x);
        cols = {};
        names = {};
        f = fieldnames(a);
        for k = 1:numel(f)
            nm = f{k};
            if strcmp(nm, 'Time') || strcmp(nm, 'Data') || strcmp(nm, 'Properties')
                continue;
            end
            col = a.(nm);
            if (isnumeric(col) || islogical(col)) && isvector(col) && numel(col) == n
                cols{end + 1} = double(col(:));
                names{end + 1} = nm;
            end
        end
        if isempty(cols)
            if isnumeric(a.Data) && size(a.Data, 1) == n
                if isvector(a.Data)
                    cols{1} = double(a.Data(:));
                else
                    for k = 1:size(a.Data, 2)
                        cols{k} = double(a.Data(:, k));
                    end
                end
                names{1} = 'Var1';
            else
                error('Adytum:InvalidArgument', 'stackedplot: timetable has no numeric data');
            end
        end
        default_labels = names;
        Y = zeros(n, numel(cols));
        for k = 1:numel(cols)
            Y(:, k) = cols{k};
        end
    elseif istable(a)
        Y = table2array(a);
        if ~(isnumeric(Y) || islogical(Y)) || isempty(Y)
            error('Adytum:InvalidArgument', 'stackedplot: table must have numeric data');
        end
        if isvector(Y)
            Y = double(Y(:));
        else
            Y = double(Y);
        end
        x = (1:size(Y, 1))';
        try
            default_labels = a.Properties.VariableNames;
        catch
            default_labels = {};
        end
    elseif isnumeric(a) || islogical(a)
        if isempty(a)
            error('Adytum:InvalidArgument', 'stackedplot: data must not be empty');
        end
        if isvector(a)
            Y = double(a(:));
        else
            Y = double(a);
        end
        x = (1:size(Y, 1))';
    elseif iscell(a)
        nv = numel(a);
        if nv < 1
            error('Adytum:InvalidArgument', 'stackedplot: cell data must not be empty');
        end
        n = -1;
        cols = {};
        for k = 1:nv
            e = a{k};
            if ~(isnumeric(e) || islogical(e)) || ~isvector(e) || isempty(e)
                error('Adytum:InvalidArgument', 'stackedplot: cell entries must be numeric vectors');
            end
            if n < 0
                n = numel(e);
            elseif numel(e) ~= n
                error('Adytum:DimensionsMismatch', 'stackedplot: cell vectors must have equal length');
            end
            cols{k} = double(e(:));
        end
        Y = zeros(n, nv);
        for k = 1:nv
            Y(:, k) = cols{k};
        end
        x = (1:n)';
    else
        error('Adytum:InvalidArgument', 'stackedplot: unsupported data type');
    end
else
    xa = data_args{1};
    if ~(isnumeric(xa) || islogical(xa)) || ~isvector(xa) || isempty(xa)
        error('Adytum:InvalidArgument', 'stackedplot: x must be a nonempty numeric vector');
    end
    x = double(xa(:));
    n = numel(x);
    Y = [];
    nv = 0;
    for k = 2:numel(data_args)
        a = data_args{k};
        if ~(isnumeric(a) || islogical(a)) || isempty(a)
            error('Adytum:InvalidArgument', 'stackedplot: response data must be numeric');
        end
        if isvector(a)
            if numel(a) ~= n
                error('Adytum:DimensionsMismatch', 'stackedplot: response length must match x');
            end
            Y = [Y double(a(:))];
            nv = nv + 1;
        else
            if size(a, 1) ~= n
                error('Adytum:DimensionsMismatch', 'stackedplot: response rows must match x');
            end
            Y = [Y double(a)];
            nv = nv + size(a, 2);
        end
    end
    if nv < 1
        error('Adytum:InvalidArgument', 'stackedplot: expected response data');
    end
end
if isvector(Y)
    Y = Y(:);
end
n = size(Y, 1);
nv = size(Y, 2);
if nv < 1 || n < 1
    error('Adytum:InvalidArgument', 'stackedplot: data must have at least one value');
end
if ~isnumeric(Y)
    error('Adytum:InvalidArgument', 'stackedplot: Y data must be numeric');
end
if isempty(labels_opt)
    if numel(default_labels) == nv
        labels = default_labels;
    else
        labels = cell(1, nv);
        for k = 1:nv
            labels{k} = sprintf('Y%d', k);
        end
    end
else
    if ischar(labels_opt) || isstring(labels_opt)
        if numel(labels_opt) > 1 && isstring(labels_opt)
            labels = cell(1, numel(labels_opt));
            for k = 1:numel(labels_opt)
                labels{k} = char(labels_opt(k));
            end
        else
            labels = {char(labels_opt)};
        end
    elseif iscell(labels_opt)
        labels = labels_opt;
    else
        error('Adytum:InvalidArgument', 'stackedplot: Labels must be a cell array of text');
    end
    if numel(labels) ~= nv
        error('Adytum:DimensionsMismatch', 'stackedplot: Labels length must match the number of variables');
    end
    for k = 1:nv
        if ~(ischar(labels{k}) || isstring(labels{k}))
            error('Adytum:InvalidArgument', 'stackedplot: Labels entries must be text');
        end
        labels{k} = char(labels{k});
    end
end
fig = figure;
axes_cell = cell(1, nv);
for k = 1:nv
    ah = subplot(nv, 1, k);
    axes_cell{k} = ah;
    plot(x, Y(:, k));
    ylabel(labels{k});
    grid on;
end
if ~isempty(title_txt)
    sgtitle(title_txt);
end
h = struct('Type', 'stackedplot', 'XData', x, 'YData', Y, ...
    'Title', title_txt, 'NumAxes', nv, 'Figure', fig);
h.Labels = labels;
h.Axes = axes_cell;
end
