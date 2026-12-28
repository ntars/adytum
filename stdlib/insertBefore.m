function out = insertBefore(str, pat, ins)
% INSERTBEFORE  Insert text before the first occurrence of pat.
idx = strfind(str, pat);
if isempty(idx)
    out = str;
    return;
end
i = idx(1);
out = [str(1:i - 1), ins, str(i:numel(str))];
end
