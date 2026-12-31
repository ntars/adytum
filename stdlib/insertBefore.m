function out = insertBefore(str, pat, newstr)
% INSERTBEFORE  Insert text before occurrences of a pattern.
out = char(str);
pat = char(pat);
newstr = char(newstr);
idx = strfind(out, pat);
for k = numel(idx):-1:1
    p = idx(k);
    out = [out(1:p-1), newstr, out(p:end)];
end
end
