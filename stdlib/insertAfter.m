function out = insertAfter(str, pat, ins)
% INSERTAFTER  Insert text after the first occurrence of pat.
idx = strfind(str, pat);
if isempty(idx)
    out = str;
    return;
end
i = idx(1) + numel(pat);
out = [str(1:i - 1), ins, str(i:numel(str))];
end
