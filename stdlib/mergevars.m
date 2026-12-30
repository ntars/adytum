function T2 = mergevars(T, vars, varargin)
% MERGEVARS  Merge several table variables into one cell column.
%   T2 = mergevars(T, vars) replaces the named variables by one variable
%   (default name = first variable name) whose cells hold the row-wise
%   horizontal concatenation of the merged columns (numeric row vector when
%   all columns are numeric, otherwise a cell row).
%   Name-Value: 'NewVariableName', name.
    if nargin < 2
        error('Adytum:InvalidArgument', 'mergevars: expected (T, vars)');
    end
    if ~istable(T)
        error('Adytum:InvalidArgument', 'mergevars: first argument must be a table');
    end
    if ischar(vars)
        vars = {vars};
    end
    newName = '';
    i = 1;
    while i <= numel(varargin)
        if i + 1 <= numel(varargin) && ischar(varargin{i}) && strcmpi(varargin{i}, 'NewVariableName')
            newName = varargin{i + 1};
            i = i + 2;
            continue;
        end
        i = i + 1;
    end
    allNames = fieldnames(T);
    nrows = size(T, 1);
    nv = numel(vars);
    if nv == 0
        T2 = T;
        return;
    end
    if isempty(newName)
        newName = vars{1};
    end
    cols = cell(1, nv);
    allNum = 1;
    for k = 1:nv
        found = 0;
        for j = 1:numel(allNames)
            if strcmp(allNames{j}, vars{k})
                found = 1;
                break;
            end
        end
        if ~found
            error('Adytum:InvalidArgument', 'mergevars: unknown variable name');
        end
        col = T.(vars{k});
        col = col(:);
        cols{k} = col;
        if iscell(col)
            allNum = 0;
        end
    end
    merged = cell(nrows, 1);
    if allNum
        for r = 1:nrows
            row = zeros(1, nv);
            for k = 1:nv
                row(k) = cols{k}(r);
            end
            merged{r} = row;
        end
    else
        for r = 1:nrows
            row = cell(1, nv);
            for k = 1:nv
                if iscell(cols{k})
                    row{k} = cols{k}{r};
                else
                    row{k} = cols{k}(r);
                end
            end
            merged{r} = row;
        end
    end
    outCols = {};
    outNames = {};
    placed = 0;
    for j = 1:numel(allNames)
        nm = allNames{j};
        inVars = 0;
        for k = 1:nv
            if strcmp(nm, vars{k})
                inVars = 1;
                break;
            end
        end
        if inVars
            if ~placed
                outCols{numel(outCols) + 1} = merged;
                outNames{numel(outNames) + 1} = newName;
                placed = 1;
            end
            continue;
        end
        col = T.(nm);
        outCols{numel(outCols) + 1} = col;
        outNames{numel(outNames) + 1} = nm;
    end
    T2 = table(outCols{:}, 'VariableNames', outNames);
end
