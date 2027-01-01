function out = strip(str, side)
% STRIP  Remove leading and/or trailing whitespace (default both).
if nargin < 2 || isempty(side)
    side = 'both';
end
side = lower(char(side));
if isstring(str)
    if numel(str) == 1
        out = string(strip_char(char(str), side));
        return;
    end
    sz = size(str);
    out = strings(sz);
    for k = 1:numel(str)
        out(k) = string(strip_char(char(str(k)), side));
    end
    return;
end
if iscellstr(str)
    out = cell(size(str));
    for k = 1:numel(str)
        out{k} = strip_char(str{k}, side);
    end
    return;
end
if ~ischar(str)
    error('Adytum:InvalidArgument', 'strip: expected char, string or cellstr');
end
out = strip_char(str, side);
end

function out = strip_char(s, side)
if isempty(s)
    out = s;
    return;
end
i = 1;
j = numel(s);
if strcmp(side, 'both') || strcmp(side, 'left')
    while i <= j && isspace(s(i))
        i = i + 1;
    end
end
if strcmp(side, 'both') || strcmp(side, 'right')
    while j >= i && isspace(s(j))
        j = j - 1;
    end
end
if i > j
    out = '';
else
    out = s(i:j);
end
end
