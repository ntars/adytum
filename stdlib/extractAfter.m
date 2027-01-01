function out = extractAfter(str, pat)
% EXTRACTAFTER  Substring after the first occurrence of pat or a position.
if isstring(str)
    if numel(str) == 1
        out = string(extract_one(char(str), pat));
        return;
    end
    sz = size(str);
    vals = strings(sz);
    for k = 1:numel(str)
        vals(k) = string(extract_one(char(str(k)), pat));
    end
    out = vals;
    return;
end
if iscellstr(str)
    out = cell(size(str));
    for k = 1:numel(str)
        out{k} = extract_one(str{k}, pat);
    end
    return;
end
if ~ischar(str)
    error('Adytum:InvalidArgument', 'extract: STR must be char, string or cellstr');
end
out = extract_one(str, pat);
end

function out = extract_one(s, pat)
if isnumeric(pat)
    p = round(double(pat));
    n = numel(s);
    if p < 0
        out = s;
    elseif p >= n
        out = '';
    else
        out = s(p + 1:end);
    end
    return;
end
if isstring(pat), pat = char(pat); end
idx = strfind(s, pat);
if isempty(idx)
    out = '';
    return;
end
out = s(idx(1) + numel(pat):end);
end
