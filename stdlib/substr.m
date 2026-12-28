function out = substr(str, offset, len)
% SUBSTR  Substring starting at 1-based offset with length len.
if nargin < 3
    len = numel(str) - offset + 1;
end
a = max(1, offset);
b = min(numel(str), offset + len - 1);
if b < a
    out = '';
else
    out = str(a:b);
end
end
