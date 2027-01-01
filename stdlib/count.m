function n = count(str, pat)
% COUNT  Number of non-overlapping occurrences of pat inside str.
if isstring(pat), pat = char(pat); end
if iscell(pat)
    total = zeros(size(str));
    for j = 1:numel(pat)
        total = total + count(str, pat{j});
    end
    n = total;
    return;
end
if isstring(str) && numel(str) == 1
    n = count_one(char(str), pat);
    return;
end
if iscell(str) || isstring(str)
    n = zeros(size(str));
    for k = 1:numel(str)
        if iscell(str)
            v = str{k};
        else
            v = char(str(k));
        end
        if isstring(v), v = char(v); end
        n(k) = count_one(v, pat);
    end
    if numel(n) == 1
        n = n(1);
    end
    return;
end
if isstring(str), str = char(str); end
n = count_one(str, pat);
end

function c = count_one(s, pat)
if isempty(pat) || numel(pat) > numel(s)
    c = 0;
    return;
end
idx = strfind(s, pat);
c = 0;
last_end = 0;
L = numel(pat);
for k = 1:numel(idx)
    if idx(k) > last_end
        c = c + 1;
        last_end = idx(k) + L - 1;
    end
end
end
