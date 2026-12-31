function out = insertAfter(str, pat, newstr)
% INSERTAFTER  Insert text after occurrences of a pattern.
out = char(str);
pat = char(pat);
newstr = char(newstr);
idx = strfind(out, pat);
for k = numel(idx):-1:1
    p = idx(k) + numel(pat) - 1;
    out = [out(1:p), newstr, out(p+1:end)];
end
end
