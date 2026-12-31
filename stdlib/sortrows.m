function B = sortrows(A, spec, direction)
% SORTROWS  Sort matrix rows or table rows by columns / variable names.
%   B = sortrows(A)
%   B = sortrows(A, cols)            % cols: numeric vector, +/- = asc/desc
%   B = sortrows(A, 'descend')
%   B = sortrows(T, 'X') or sortrows(T, {'X','Y'})
% Stable lexicographic sort (ties keep original row order).
if nargin < 2
    spec = [];
end
if nargin < 3
    direction = [];
end
if istable(A)
    names = A.Properties.VariableNames;
    ncol = numel(names);
    n = height(A);
    if isempty(spec)
        colnums = 1;
        signs = 1;
    elseif isnumeric(spec)
        [colnums, signs] = parse_numeric_keys(spec, ncol);
    elseif ischar(spec)
        if strcmpi(spec, 'descend') || strcmpi(spec, 'ascend')
            colnums = 1:ncol;
            if strcmpi(spec, 'descend'), signs = -ones(1, ncol); else, signs = ones(1, ncol); end
        else
            idx = find(strcmp(spec, names), 1);
            if isempty(idx)
                error('Adytum:InvalidArgument', 'sortrows: unknown variable name');
            end
            colnums = idx; signs = 1;
            if ~isempty(direction) && (ischar(direction) || isstring(direction))
                if strcmpi(char(direction), 'descend')
                    signs = -1;
                end
            end
        end
    elseif iscell(spec)
        colnums = []; signs = [];
        for k = 1:numel(spec)
            if ischar(spec{k})
                if strcmpi(spec{k}, 'descend')
                    colnums(end+1) = k; signs(end+1) = -1;
                elseif strcmpi(spec{k}, 'ascend')
                    colnums(end+1) = k; signs(end+1) = 1;
                else
                    idx = find(strcmp(spec{k}, names), 1);
                    if isempty(idx)
                        error('Adytum:InvalidArgument', 'sortrows: unknown variable name');
                    end
                    colnums(end+1) = idx; signs(end+1) = 1;
                end
            else
                error('Adytum:InvalidArgument', 'sortrows: invalid key specification');
            end
        end
    else
        error('Adytum:InvalidArgument', 'sortrows: invalid key specification');
    end
    cols = cell(1, numel(colnums));
    for k = 1:numel(colnums)
        cols{k} = A.(names{colnums(k)});
    end
    order = stable_order(cols, signs, n);
    if n > 0
        B = A(order, :);
    else
        B = A;
    end
else
    if ~isnumeric(A) && ~islogical(A)
        error('Adytum:InvalidArgument', 'sortrows: expected a matrix or table');
    end
    [n, ncol] = size(A);
    if isempty(spec)
        colnums = 1:ncol;
        signs = ones(1, ncol);
    elseif isnumeric(spec)
        [colnums, signs] = parse_numeric_keys(spec, ncol);
    elseif ischar(spec)
        if strcmpi(spec, 'descend') || strcmpi(spec, 'ascend')
            colnums = 1:ncol;
            if strcmpi(spec, 'descend'), signs = -ones(1, ncol); else, signs = ones(1, ncol); end
        else
            error('Adytum:InvalidArgument', 'sortrows: invalid key specification');
        end
    elseif iscell(spec)
        colnums = [];
        signs = [];
        for k = 1:numel(spec)
            if ischar(spec{k}) && strcmpi(spec{k}, 'descend')
                colnums(end+1) = k; signs(end+1) = -1;
            elseif ischar(spec{k}) && strcmpi(spec{k}, 'ascend')
                colnums(end+1) = k; signs(end+1) = 1;
            else
                error('Adytum:InvalidArgument', 'sortrows: invalid key specification');
            end
        end
    else
        error('Adytum:InvalidArgument', 'sortrows: invalid key specification');
    end
    cols = cell(1, numel(colnums));
    for k = 1:numel(colnums)
        cols{k} = A(:, colnums(k));
    end
    order = stable_order(cols, signs, n);
    B = A(order, :);
end
end

function [colnums, signs] = parse_numeric_keys(spec, ncol)
colnums = zeros(1, numel(spec));
signs = ones(1, numel(spec));
for k = 1:numel(spec)
    v = spec(k);
    if v == 0 || abs(v) > ncol
        error('Adytum:InvalidArgument', 'sortrows: column index out of range');
    end
    colnums(k) = abs(v);
    if v < 0, signs(k) = -1; else, signs(k) = 1; end
end
end

function order = stable_order(cols, signs, n)
order = 1:n;
for i = 2:n
    key = order(i);
    j = i - 1;
    while j >= 1
        c = row_cmp(cols, signs, order(j), key);
        if c > 0
            order(j + 1) = order(j);
            j = j - 1;
        else
            break;
        end
    end
    order(j + 1) = key;
end
end

function c = row_cmp(cols, signs, r1, r2)
c = 0;
for k = 1:numel(cols)
    col = cols{k};
    if iscell(col)
        a = col{r1}; b = col{r2};
        if ischar(a) && ischar(b)
            c = cmp_char(a, b);
        elseif isnumeric(a) && isnumeric(b)
            c = cmp_num(a, b);
        else
            c = 0;
        end
    else
        a = col(r1); b = col(r2);
        c = cmp_num(a, b);
    end
    if c ~= 0
        c = c * signs(k);
        return;
    end
end
end

function c = cmp_num(a, b)
if ~isreal(a) || ~isreal(b)
    ma = abs(a); mb = abs(b);
    if isnan(ma) && isnan(mb)
        c = 0;
    elseif isnan(ma)
        c = 1;
    elseif isnan(mb)
        c = -1;
    elseif ma < mb
        c = -1;
    elseif ma > mb
        c = 1;
    else
        ga = angle(a); gb = angle(b);
        if ga < gb, c = -1; elseif ga > gb, c = 1; else, c = 0; end
    end
    return;
end
if isnan(a) && isnan(b)
    c = 0;
elseif isnan(a)
    c = 1;
elseif isnan(b)
    c = -1;
elseif a < b
    c = -1;
elseif a > b
    c = 1;
else
    c = 0;
end
end

function c = cmp_char(a, b)
if strcmp(a, b)
    c = 0;
elseif a < b
    c = -1;
else
    c = 1;
end
end
