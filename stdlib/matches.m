function [tf, loc] = matches(str, pat, varargin)
% MATCHES  Determine whether a string matches any of a set of patterns.
if nargin < 2
    error('Adytum:InvalidArgument', 'matches: STR and PAT are required');
end
ignore_case = false;
i = 1;
while i <= numel(varargin)
    a = varargin{i};
    if (ischar(a) || isstring(a)) && i < numel(varargin)
        key = lower(char(a));
        if strcmp(key, 'ignorecase')
            ignore_case = logical(varargin{i + 1});
            i = i + 2;
            continue;
        end
    end
    i = i + 1;
end
pats = normalize_patterns(pat);
if ischar(str)
    if size(str, 1) > 1
        error('Adytum:InvalidArgument', 'matches: char STR must be a row vector');
    end
    [tf, loc] = match_one(str, pats, ignore_case);
    return;
end
if isstring(str)
    sz = size(str);
    tf = false(sz);
    loc = zeros(sz);
    for i = 1:numel(str)
        [tf(i), loc(i)] = match_one(char(str(i)), pats, ignore_case);
    end
    return;
end
if iscellstr(str)
    sz = size(str);
    tf = false(sz);
    loc = zeros(sz);
    for i = 1:numel(str)
        [tf(i), loc(i)] = match_one(str{i}, pats, ignore_case);
    end
    return;
end
error('Adytum:InvalidArgument', 'matches: STR must be a string, string array, or cell array of strings');
end

function pats = normalize_patterns(pat)
pats = {};
if ischar(pat)
    if size(pat, 1) > 1
        error('Adytum:InvalidArgument', 'matches: PAT char must be a row vector');
    end
    pats = {pat};
elseif isstring(pat)
    for i = 1:numel(pat)
        pats{end + 1} = char(pat(i));
    end
elseif iscellstr(pat)
    for i = 1:numel(pat)
        pats{end + 1} = pat{i};
    end
else
    error('Adytum:InvalidArgument', 'matches: PAT must be a string or cell array of strings');
end
end

function [tf, idx] = match_one(s, pats, ignore_case)
tf = false;
idx = 0;
for j = 1:numel(pats)
    if ignore_case
        eq = strcmpi(s, pats{j});
    else
        eq = strcmp(s, pats{j});
    end
    if eq
        tf = true;
        idx = j;
        return;
    end
end
end
