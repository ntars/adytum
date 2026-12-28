function out = extractAfter(str, pat)
% EXTRACTAFTER  Substring after the first occurrence of pat.
idx = strfind(str, pat);
if isempty(idx)
    out = '';
else
    out = str(idx(1) + numel(pat):numel(str));
end
end
