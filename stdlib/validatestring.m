function out = validatestring(str, validStrings)
% VALIDATESTRING  Match a string against a list (case-insensitive prefix).
s = char(str);
if ischar(validStrings)
    validStrings = {validStrings};
end
out = '';
nmatch = 0;
for k = 1:numel(validStrings)
    v = validStrings{k};
    if isstring(v), v = char(v); end
    if strcmpi(s, v)
        out = v; nmatch = 1;
        break;
    elseif strncmpi(v, s, numel(s))
        out = v;
        nmatch = nmatch + 1;
    end
end
if nmatch == 0
    error('Adytum:InvalidArgument', 'validatestring: no matching string');
elseif nmatch > 1
    error('Adytum:InvalidArgument', 'validatestring: ambiguous prefix');
end
end
