function v = genvarname(s)
% GENVARNAME  Make a valid variable name from a string.
s = strtrim(s);
out = '';
for i = 1:numel(s)
    c = s(i);
    ok = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_';
    if ok
        out(end + 1) = c;
    else
        out(end + 1) = '_';
    end
end
if isempty(out) || ~((out(1) >= 'a' && out(1) <= 'z') || (out(1) >= 'A' && out(1) <= 'Z'))
    out = ['x' out];
end
v = out;
end
