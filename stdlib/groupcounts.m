function G = groupcounts(T, groupvars)
% GROUPCOUNTS  Count occurrences of unique groups.
%   G = groupcounts(v) counts each unique value of a numeric or cellstr
%   column vector v; the result is a table with variables Group,
%   GroupCount and Percent, sorted ascending by group.
%   G = groupcounts(T, groupvars) groups table T by the named variable(s)
%   (char or cellstr); the group columns keep their names (sorted
%   ascending), followed by GroupCount and Percent columns.
    if nargin < 1
        error('Adytum:InvalidArgument', 'groupcounts: expected an input vector or table');
    end
    if nargin < 2
        G = groupcounts_vector(T);
        return;
    end
    if ~istable(T)
        error('Adytum:InvalidArgument', 'groupcounts: first argument must be a table');
    end
    if ischar(groupvars)
        names = {groupvars};
    elseif iscell(groupvars)
        names = groupvars;
    else
        error('Adytum:InvalidArgument', 'groupcounts: groupvars must be char or cellstr');
    end
    nrows = size(T, 1);
    ncols = numel(names);
    codes = zeros(nrows, ncols);
    cols = {};
    for j = 1:ncols
        col = T.(names{j});
        col = col(:);
        cols{j} = col;
        if iscell(col)
            ranks = cell_ranks(col);
            codes(:, j) = ranks;
        else
            codes(:, j) = col;
        end
    end
    [ur, cnt, rep] = unique_code_rows(codes);
    m = size(ur, 1);
    for i = 2:m
        key = ur(i, :); kc = cnt(i); kr = rep(i);
        j = i - 1;
        while j >= 1 && row_less(key, ur(j, :))
            ur(j + 1, :) = ur(j, :);
            cnt(j + 1) = cnt(j);
            rep(j + 1) = rep(j);
            j = j - 1;
        end
        ur(j + 1, :) = key;
        cnt(j + 1) = kc;
        rep(j + 1) = kr;
    end
    out_cols = {};
    for j = 1:ncols
        col = cols{j};
        val = col(rep);
        out_cols{j} = val(:);
    end
    out_cols{ncols + 1} = cnt;
    out_cols{ncols + 2} = 100 * cnt / nrows;
    out_names = {};
    for j = 1:ncols
        out_names{j} = names{j};
    end
    out_names{ncols + 1} = 'GroupCount';
    out_names{ncols + 2} = 'Percent';
    G = table(out_cols{:}, 'VariableNames', out_names);
end

function G = groupcounts_vector(v)
    v = v(:);
    n = numel(v);
    if iscell(v)
        [uniq, ranks] = sorted_unique_strings(v);
        u = numel(uniq);
        cnt = zeros(u, 1);
        for i = 1:n
            r = ranks(i);
            cnt(r) = cnt(r) + 1;
        end
        group = uniq(:);
    elseif isnumeric(v)
        group = unique(v);
        u = numel(group);
        cnt = zeros(u, 1);
        for i = 1:n
            x = v(i);
            for j = 1:u
                y = group(j);
                if x == y || (x ~= x && y ~= y)
                    cnt(j) = cnt(j) + 1;
                    break;
                end
            end
        end
        group = group(:);
    else
        error('Adytum:InvalidArgument', 'groupcounts: input must be numeric or cellstr');
    end
    G = table(group, cnt, 100 * cnt / n, 'VariableNames', {'Group', 'GroupCount', 'Percent'});
end

function ranks = cell_ranks(col)
    [uniq, ranks] = sorted_unique_strings(col);
end

function [uniq, ranks] = sorted_unique_strings(col)
    m = numel(col);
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
    if numel(u) == 0
        uniq = {};
        ranks = zeros(m, 1);
        return;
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
end

function [ur, cnt, rep] = unique_code_rows(codes)
    nrows = size(codes, 1);
    ncols = size(codes, 2);
    ur = zeros(nrows, ncols);
    cnt = zeros(nrows, 1);
    rep = zeros(nrows, 1);
    m = 0;
    for r = 1:nrows
        row = codes(r, :);
        found = 0;
        for g = 1:m
            if row_same(row, ur(g, :))
                cnt(g) = cnt(g) + 1;
                found = 1;
                break;
            end
        end
        if ~found
            m = m + 1;
            ur(m, :) = row;
            cnt(m) = 1;
            rep(m) = r;
        end
    end
    ur = reshape(ur(1:m, :), m, ncols);
    cnt = reshape(cnt(1:m), m, 1);
    rep = reshape(rep(1:m), m, 1);
end

function e = row_same(a, b)
    e = 1;
    for j = 1:numel(a)
        x = a(j); y = b(j);
        if ~(x == y || (x ~= x && y ~= y))
            e = 0;
            return;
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
