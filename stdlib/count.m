function n = count(str, pat)
% COUNT  Number of occurrences of pat inside str (char, string or cellstr).
if isstring(pat), pat = char(pat); end
if isstring(str) && numel(str) == 1
    n = numel(strfind(char(str), pat));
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
        idx = strfind(v, pat);
        n(k) = numel(idx);
    end
    if numel(n) == 1
        n = n(1);
    end
    return;
end
if isstring(str), str = char(str); end
idx = strfind(str, pat);
n = numel(idx);
end
