function W = unstack(S, data, var, varargin)
% UNSTACK  Spread one column of values into multiple table variables.
%   W = unstack(S, data, var) uses the indicator variable 'var' (values
%   become new variable names) and the data variable 'data' (values fill
%   them). Other variables form the key rows (unique, sorted ascending).
%   'NewVariableNames' overrides the generated names: cellstr matching the
%   sorted unique indicator values.
    if nargin < 3
        error('Adytum:InvalidArgument', 'unstack: expected (T, data, var)');
    end
    if ~istable(S)
        error('Adytum:InvalidArgument', 'unstack: first argument must be a table');
    end
    if ~ischar(var) || ~ischar(data)
        error('Adytum:InvalidArgument', 'unstack: data and var must be variable names');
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
    allNames = fieldnames(S);
    hasVar = 0; hasData = 0;
    for j = 1:numel(allNames)
        if strcmp(allNames{j}, var), hasVar = 1; end
        if strcmp(allNames{j}, data), hasData = 1; end
    end
    if ~hasVar || ~hasData
        error('Adytum:InvalidArgument', 'unstack: unknown variable name');
    end
    indCol = S.(var);
    indCol = indCol(:);
    dataCol = S.(data);
    dataCol = dataCol(:);
    nrows = size(S, 1);
    % collect indicator names (sorted string order)
    [indNames, indRanks] = sorted_unique(indCol);
    nind = numel(indNames);
    % key columns = all except var/data
    keyNames = {};
    keyCols = {};
    for j = 1:numel(allNames)
        nm = allNames{j};
        if strcmp(nm, var) || strcmp(nm, data)
            continue;
        end
        keyNames{numel(keyNames) + 1} = nm;
        col = S.(nm);
        keyCols{numel(keyCols) + 1} = col(:);
    end
    nk = numel(keyNames);
    codes = zeros(nrows, nk);
    for j = 1:nk
        col = keyCols{j};
        if iscell(col)
            [u, ranks] = sorted_unique(col);
            codes(:, j) = ranks;
        else
            codes(:, j) = double(col);
        end
    end
    [ur, cnt, rep] = unique_rows(codes);
    nkeys = size(ur, 1);
    % sort keys ascending
    for i = 2:nkeys
        key = ur(i, :); kr = rep(i);
        j = i - 1;
        while j >= 1 && row_less(key, ur(j, :))
            ur(j + 1, :) = ur(j, :);
            rep(j + 1) = rep(j);
            j = j - 1;
        end
        ur(j + 1, :) = key;
        rep(j + 1) = kr;
    end
    if ischar(newNamesOpt)
        newNamesOpt = {newNamesOpt};
    end
    if numel(newNamesOpt) == nind && nind > 0
        outNamesNew = newNamesOpt;
    elseif iscell(indNames)
        outNamesNew = indNames;
    else
        % MATLAB derives names for numeric/categorical indicator values as
        % <indicator variable>_<value> (e.g. D_4, D_5, D_6).
        outNamesNew = cell(1, nind);
        for j = 1:nind
            outNamesNew{j} = [var '_' sprintf('%.15g', indNames(j))];
        end
    end
    isNumData = ~iscell(dataCol);
    if isNumData
        dataMat = NaN(nkeys, nind);
    else
        dataMat = cell(nkeys, nind);
        for a = 1:nkeys
            for b = 1:nind
                dataMat{a, b} = '';
            end
        end
    end
    for r = 1:nrows
        kr = 0;
        for g = 1:nkeys
            same = 1;
            for j = 1:nk
                x = codes(r, j); y = ur(g, j);
                if ~(x == y || (x ~= x && y ~= y))
                    same = 0;
                    break;
                end
            end
            if same
                kr = g;
                break;
            end
        end
        ci = indRanks(r);
        if kr > 0 && ci > 0
            if isNumData
                dataMat(kr, ci) = double(dataCol(r));
            else
                dataMat{kr, ci} = dataCol{r};
            end
        end
    end
    outCols = {};
    outNames = {};
    for j = 1:nk
        col = keyCols{j};
        val = col(rep);
        outCols{numel(outCols) + 1} = val(:);
        outNames{numel(outNames) + 1} = keyNames{j};
    end
    for j = 1:nind
        if isNumData
            outCols{numel(outCols) + 1} = dataMat(:, j);
        else
            outCols{numel(outCols) + 1} = dataMat(:, j);
        end
        outNames{numel(outNames) + 1} = outNamesNew{j};
    end
    W = table(outCols{:}, 'VariableNames', outNames);
end

function [uniq, ranks] = sorted_unique(col)
    m = numel(col);
    if m == 0
        uniq = {};
        ranks = zeros(0, 1);
        return;
    end
    if iscell(col)
        u = {};
        for i = 1:m
            s = col{i};
            found = 0;
            for j = 1:numel(u)
                if strcmp(s, u{j})
                    found = 1;
                    break;
                end
            end
            if ~found
                u{numel(u) + 1} = s;
            end
        end
        su = sort(u);
        if size(su, 1) > 1
            su = su(:)';
        end
        uniq = su;
        ranks = zeros(m, 1);
        for i = 1:m
            for j = 1:numel(uniq)
                if strcmp(col{i}, uniq{j})
                    ranks(i) = j;
                    break;
                end
            end
        end
    else
        uniq = unique(col);
        uniq = uniq(:);
        ranks = zeros(m, 1);
        for i = 1:m
            for j = 1:numel(uniq)
                if col(i) == uniq(j)
                    ranks(i) = j;
                    break;
                end
            end
        end
    end
end

function [ur, cnt, rep] = unique_rows(codes)
    nrows = size(codes, 1);
    ncols = size(codes, 2);
    ur = zeros(0, ncols);
    cnt = zeros(0, 1);
    rep = zeros(0, 1);
    for r = 1:nrows
        row = codes(r, :);
        found = 0;
        for g = 1:size(ur, 1)
            same = 1;
            for j = 1:ncols
                x = row(j); y = ur(g, j);
                if ~(x == y || (x ~= x && y ~= y))
                    same = 0;
                    break;
                end
            end
            if same
                cnt(g) = cnt(g) + 1;
                found = 1;
                break;
            end
        end
        if ~found
            g = size(ur, 1) + 1;
            ur(g, :) = row;
            cnt(g) = 1;
            rep(g) = r;
        end
    end
end

function l = row_less(a, b)
    l = 0;
    for j = 1:numel(a)
        x = a(j); y = b(j);
        if x < y
            l = 1;
            return;
        elseif x > y
            return;
        end
    end
end
