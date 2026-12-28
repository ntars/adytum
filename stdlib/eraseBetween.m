function out = eraseBetween(str, startPat, endPat)
% ERASEBETWEEN  Remove text between startPat and endPat (first pair).
i = strfind(str, startPat);
j = strfind(str, endPat);
if isempty(i) || isempty(j)
    out = str;
    return;
end
s = i(1);
e = 0;
for k = 1:numel(j)
    if j(k) >= s
        e = j(k);
        break;
    end
end
if e == 0
    out = str;
    return;
end
out = [str(1:s - 1), str(e + numel(endPat):numel(str))];
end
