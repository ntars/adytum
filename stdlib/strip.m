function out = strip(str, side)
% STRIP  Remove leading and/or trailing whitespace (default both).
%   strip(str, side) with side 'left'/'right'/'both', or
%   strip(str, chars) to strip the given characters from both ends.
if nargin < 2 || isempty(side)
    side = 'both';
end
side = lower(char(side));
if ~strcmp(side, 'left') && ~strcmp(side, 'right') && ~strcmp(side, 'both')
    % Character-set form: strip those characters from both ends.
    out = strip_chars(str, side);
    return;
end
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

function out = strip_chars(str, chars)
if isstring(str)
    if numel(str) == 1
        out = string(strip_chars_char(char(str), chars));
        return;
    end
    sz = size(str);
    out = strings(sz);
    for k = 1:numel(str)
        out(k) = string(strip_chars_char(char(str(k)), chars));
    end
    return;
end
if iscellstr(str)
    out = cell(size(str));
    for k = 1:numel(str)
        out{k} = strip_chars_char(str{k}, chars);
    end
    return;
end
out = strip_chars_char(str, chars);
end

function out = strip_chars_char(s, chars)
if isempty(s)
    out = s;
    return;
end
i = 1;
j = numel(s);
while i <= j && ~isempty(find(chars == s(i), 1))
    i = i + 1;
end
while j >= i && ~isempty(find(chars == s(j), 1))
    j = j - 1;
end
if i > j
    out = '';
else
    out = s(i:j);
end
end
