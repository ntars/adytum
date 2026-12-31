function [tf, loc] = matches(str, pat)
% MATCHES  Determine whether a string matches any of a set of patterns.
%   TF = matches(STR, PAT) returns true when STR matches one of the
%   patterns in PAT. STR may be a character row vector, a cell array of
%   character vectors, or a string array. PAT may be a character vector,
%   a string array, or a cell array of character vectors.
%   [TF, LOC] = matches(...) also returns the 1-based index of the first
%   matching pattern, or 0 when there is no match. TF and LOC keep the
%   shape of STR.
if nargin < 2
    error('Adytum:InvalidArgument', 'matches: STR and PAT are required');
end
pats = normalize_patterns(pat);
if ischar(str)
    if size(str, 1) > 1
        error('Adytum:InvalidArgument', 'matches: char STR must be a row vector');
    end
    [tf, loc] = match_one(str, pats);
    return;
end
if isstring(str)
    sz = size(str);
    tf = false(sz);
    loc = zeros(sz);
    for i = 1:numel(str)
        [tf(i), loc(i)] = match_one(char(str(i)), pats);
    end
    return;
end
if iscellstr(str)
    sz = size(str);
    tf = false(sz);
    loc = zeros(sz);
    for i = 1:numel(str)
        [tf(i), loc(i)] = match_one(str{i}, pats);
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

function [tf, idx] = match_one(s, pats)
tf = false;
idx = 0;
for j = 1:numel(pats)
    if strcmp(s, pats{j})
        tf = true;
        idx = j;
        return;
    end
end
end
