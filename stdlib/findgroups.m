function [G, ID] = findgroups(x)
% FINDGROUPS  Group indices from grouping vector (numeric, cellstr or string).
x = x(:);
if isstring(x)
    vals = {};
    for k = 1:numel(x)
        vals{k} = char(x(k));
    end
elseif iscell(x)
    vals = x;
else
    ID = unique(x);
    G = zeros(size(x));
    for i = 1:numel(x)
        G(i) = find(ID == x(i), 1);
    end
    return;
end
u = {};
for i = 1:numel(vals)
    s = vals{i};
    if isstring(s), s = char(s); end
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
if numel(u) > 1
    u = sort(u);
end
ID = u(:);
G = zeros(numel(vals), 1);
for i = 1:numel(vals)
    s = vals{i};
    if isstring(s), s = char(s); end
    for j = 1:numel(ID)
        if strcmp(s, ID{j})
            G(i) = j;
            break;
        end
    end
end
end
