function tf = iscellstr(c)
% ISCELLSTR  True when c is a cell array of character vectors.
if ~iscell(c)
    tf = 0;
    return;
end
tf = 1;
for k = 1:numel(c)
    if ~ischar(c{k})
        tf = 0;
        return;
    end
end
end
