function S = stack(T, vars, varargin)
% STACK  Stack multiple table variables into one data variable.
%   S = stack(T, vars) takes the columns named in vars (char or cellstr)
%   and stacks them vertically: untouched columns are repeated, an
%   Indicator variable holds the source variable name and Data holds the
%   value. Options: 'NewDataVariableName' (default 'Data') and
%   'IndicatorVariableName' (default 'Indicator').
    if nargin < 2
        error('Adytum:InvalidArgument', 'stack: expected (T, vars)');
    end
    if ~istable(T)
        error('Adytum:InvalidArgument', 'stack: first argument must be a table');
    end
    if ischar(vars)
        vars = {vars};
    end
    dataName = 'Data';
    indName = 'Indicator';
    i = 1;
    while i <= numel(varargin)
        if i + 1 <= numel(varargin) && ischar(varargin{i})
            key = varargin{i};
            if strcmpi(key, 'NewDataVariableName')
                dataName = varargin{i + 1};
                i = i + 2;
                continue;
            elseif strcmpi(key, 'IndicatorVariableName')
                indName = varargin{i + 1};
                i = i + 2;
                continue;
            end
        end
        i = i + 1;
    end
    allNames = fieldnames(T);
    nrows = size(T, 1);
    nv = numel(vars);
    total = nrows * nv;
    rep = zeros(total, 1);
    for k = 1:nv
        rep((k - 1) * nrows + 1:k * nrows) = (1:nrows)';
    end
    % stack target columns
    stackCols = cell(1, nv);
    anyCell = 0;
    anyNum = 0;
    for k = 1:nv
        if ~isfield_table(T, vars{k})
            error('Adytum:InvalidArgument', 'stack: unknown variable name');
        end
        col = T.(vars{k});
        col = col(:);
        stackCols{k} = col;
        if iscell(col)
            anyCell = 1;
        elseif isnumeric(col) || islogical(col)
            anyNum = 1;
        end
    end
    if anyCell && anyNum
        error('Adytum:InvalidArgument', 'stack: variables must be all numeric or all text');
    end
    if anyCell
        data = cell(total, 1);
        for k = 1:nv
            col = stackCols{k};
            base = (k - 1) * nrows;
            for r = 1:nrows
                data{base + r} = col{r};
            end
        end
    else
        data = zeros(total, 1);
        for k = 1:nv
            col = stackCols{k};
            base = (k - 1) * nrows;
            data(base + 1:base + nrows) = double(col);
        end
    end
    ind = cell(total, 1);
    for k = 1:nv
        base = (k - 1) * nrows;
        for r = 1:nrows
            ind{base + r} = vars{k};
        end
    end
    % assemble kept columns + indicator + data
    outCols = {};
    outNames = {};
    for j = 1:numel(allNames)
        nm = allNames{j};
        skip = 0;
        for k = 1:nv
            if strcmp(nm, vars{k})
                skip = 1;
                break;
            end
        end
        if skip
            continue;
        end
        col = T.(nm);
        col = col(:);
        val = col(rep);
        outCols{numel(outCols) + 1} = val(:);
        outNames{numel(outNames) + 1} = nm;
    end
    outCols{numel(outCols) + 1} = ind;
    outNames{numel(outNames) + 1} = indName;
    outCols{numel(outCols) + 1} = data;
    outNames{numel(outNames) + 1} = dataName;
    S = table(outCols{:}, 'VariableNames', outNames);
end

function tf = isfield_table(T, name)
    tf = 0;
    names = fieldnames(T);
    for j = 1:numel(names)
        if strcmp(names{j}, name)
            tf = 1;
            return;
        end
    end
end
