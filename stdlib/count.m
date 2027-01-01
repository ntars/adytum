function n = count(str, pat)
% COUNT  Number of occurrences of pat inside str (char, string or cellstr).
if iscell(str) || isstring(str)
    n = zeros(size(str));
    for k = 1:numel(str)
        if iscell(str)
            v = str{k};
        else
            v = char(str(k));
        end
        idx = strfind(v, pat);
        n(k) = numel(idx);
    end
    if numel(n) == 1
        n = n(1);
    end
    return;
end
idx = strfind(str, pat);
n = numel(idx);
end
