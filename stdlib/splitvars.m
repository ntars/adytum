function T2 = splitvars(T, var, varargin)
% SPLITVARS  Split a table variable of vectors into multiple variables.
%   T2 = splitvars(T, var) expands the cell column 'var' whose elements
%   are equal-length numeric vectors (or cell rows) into columns named
%   var_1, var_2, ... at the position of the original variable.
%   'NewVariableNames' provides explicit names (cellstr).
    if nargin < 2
        error('Adytum:InvalidArgument', 'splitvars: expected (T, var)');
    end
    if ~istable(T)
        error('Adytum:InvalidArgument', 'splitvars: first argument must be a table');
    end
    if ~ischar(var)
        error('Adytum:InvalidArgument', 'splitvars: variable name must be char');
    end
    newNamesOpt = {};
    i = 1;
    while i <= numel(varargin)
        if i + 1 <= numel(varargin) && ischar(varargin{i}) && strcmpi(varargin{i}, 'NewVariableNames')
            newNamesOpt = varargin{i + 1};
            i = i + 2;
            continue;
        end
        i = i + 1;
    end
    allNames = fieldnames(T);
    hasVar = 0;
    for j = 1:numel(allNames)
        if strcmp(allNames{j}, var)
            hasVar = 1;
            break;
        end
    end
    if ~hasVar
        error('Adytum:InvalidArgument', 'splitvars: unknown variable name');
    end
    col = T.(var);
    nrows = size(T, 1);
    if ~iscell(col)
        error('Adytum:InvalidArgument', 'splitvars: variable does not contain split-able values');
    end
    szc = size(col);
    if szc(1) == nrows && szc(2) > 1
        % N x k cell variable: each column becomes a new variable.
        k = szc(2);
        isNum = 0;
        useFlat = 0;
    else
        col = col(:);
        first = col{1};
        useFlat = 1;
        if isnumeric(first) || islogical(first)
            k = numel(first);
            isNum = 1;
        elseif iscell(first)
            k = numel(first);
            isNum = 0;
        else
            error('Adytum:InvalidArgument', 'splitvars: variable elements must be vectors or cell rows');
        end
    end
    if ischar(newNamesOpt)
        newNamesOpt = {newNamesOpt};
    end
    namesNew = {};
    for j = 1:k
        if numel(newNamesOpt) == k
            namesNew{j} = newNamesOpt{j};
        else
            namesNew{j} = [var '_' num2str(j)];
        end
    end
    newCols = {};
    if ~useFlat
        for j = 1:k
            cc = cell(nrows, 1);
            newCols{j} = cc;
        end
        for r = 1:nrows
            for j = 1:k
                newCols{j}{r} = col{r, j};
            end
        end
    elseif isNum
        mat = zeros(nrows, k);
        for r = 1:nrows
            e = col{r};
            if numel(e) ~= k
                error('Adytum:InvalidArgument', 'splitvars: inconsistent element lengths');
            end
            for j = 1:k
                mat(r, j) = e(j);
            end
        end
        for j = 1:k
            newCols{j} = mat(:, j);
        end
    else
        for j = 1:k
            cc = cell(nrows, 1);
            newCols{j} = cc;
        end
        for r = 1:nrows
            e = col{r};
            if numel(e) ~= k
                error('Adytum:InvalidArgument', 'splitvars: inconsistent element lengths');
            end
            for j = 1:k
                newCols{j}{r} = e{j};
            end
        end
    end
    outCols = {};
    outNames = {};
    for j = 1:numel(allNames)
        nm = allNames{j};
        if strcmp(nm, var)
            for q = 1:k
                outCols{numel(outCols) + 1} = newCols{q};
                outNames{numel(outNames) + 1} = namesNew{q};
            end
            continue;
        end
        outCols{numel(outCols) + 1} = T.(nm);
        outNames{numel(outNames) + 1} = nm;
    end
    T2 = table(outCols{:}, 'VariableNames', outNames);
end
