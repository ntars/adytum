function out = extractBefore(str, pat)
% EXTRACTBEFORE  Substring before the first occurrence of pat.
idx = strfind(str, pat);
if isempty(idx)
    out = '';
else
    out = str(1:idx(1) - 1);
end
end
