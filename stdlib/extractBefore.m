function out = extractBefore(str, pat)
% EXTRACTBEFORE  Substring before the first occurrence of pat or a position.
if isstring(str)
    if numel(str) == 1
        out = string(extract_one(char(str), pat, true));
        return;
    end
    sz = size(str);
    vals = strings(sz);
    for k = 1:numel(str)
        vals(k) = string(extract_one(char(str(k)), pat, true));
    end
    out = vals;
    return;
end
if iscellstr(str)
    out = cell(size(str));
    for k = 1:numel(str)
        out{k} = extract_one(str{k}, pat, true);
    end
    return;
end
if ~ischar(str)
    error('Adytum:InvalidArgument', 'extract: STR must be char, string or cellstr');
end
out = extract_one(str, pat, true);
end

function out = extract_one(s, pat, before)
if isnumeric(pat)
    p = round(double(pat));
    n = numel(s);
    if p <= 1
        out = '';
    elseif p > n + 1
        out = s;
    else
        out = s(1:p - 1);
    end
    return;
end
if isstring(pat), pat = char(pat); end
idx = strfind(s, pat);
if isempty(idx)
    out = '';
    return;
end
out = s(1:idx(1) - 1);
end
