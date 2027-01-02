function out = strip(str, chars, side)
% STRIP  Remove leading and/or trailing whitespace or characters.
%   strip(str), strip(str, side), strip(str, chars) and
%   strip(str, chars, side) with side 'left'/'right'/'both'.
if nargin < 2
    side = 'both';
    chars = [];
elseif nargin == 2 && is_strip_side(chars)
    side = lower(char(chars));
    chars = [];
elseif nargin == 2
    side = 'both';
else
    side = lower(char(side));
    if ~is_strip_side(side)
        error('Adytum:InvalidArgument', 'strip: side must be ''left'', ''right'' or ''both''');
    end
end
if ~isempty(chars)
    out = strip_chars(str, char(chars), side);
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

function tf = is_strip_side(v)
s = lower(char(v));
tf = strcmp(s, 'left') || strcmp(s, 'right') || strcmp(s, 'both');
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

function out = strip_chars(str, chars, side)
if nargin < 3
    side = 'both';
end
if isstring(str)
    if numel(str) == 1
        out = string(strip_chars_char(char(str), chars, side));
        return;
    end
    sz = size(str);
    out = strings(sz);
    for k = 1:numel(str)
        out(k) = string(strip_chars_char(char(str(k)), chars, side));
    end
    return;
end
if iscellstr(str)
    out = cell(size(str));
    for k = 1:numel(str)
        out{k} = strip_chars_char(str{k}, chars, side);
    end
    return;
end
out = strip_chars_char(str, chars, side);
end

function out = strip_chars_char(s, chars, side)
if nargin < 3
    side = 'both';
end
if isempty(s)
    out = s;
    return;
end
i = 1;
j = numel(s);
if strcmp(side, 'both') || strcmp(side, 'left')
    while i <= j && ~isempty(find(chars == s(i), 1))
        i = i + 1;
    end
end
if strcmp(side, 'both') || strcmp(side, 'right')
    while j >= i && ~isempty(find(chars == s(j), 1))
        j = j - 1;
    end
end
if i > j
    out = '';
else
    out = s(i:j);
end
end
