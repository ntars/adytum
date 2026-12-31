function out = ls(pattern)
% LS  List directory contents.
if nargin < 1 || isempty(pattern)
    pattern = '.';
end
d = dir(pattern);
names = {};
for k = 1:numel(d)
    names{end + 1} = d(k).name;
end
if nargout > 0
    if isempty(names)
        out = '';
    else
        out = char(names);
    end
else
    for k = 1:numel(names)
        fprintf('%s\n', names{k});
    end
    out = '';
end
end
