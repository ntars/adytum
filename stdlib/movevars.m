function T = movevars(T, vars, where, ref)
% MOVEVARS  Reorder table variables relative to a reference variable.
if nargin < 3 || isempty(where), where = 'Before'; end
names = T.Properties.VariableNames;
mv = {};
if ischar(vars)
    mv = {vars};
elseif isstring(vars)
    for k = 1:numel(vars), mv{end + 1} = char(vars(k)); end
else
    mv = vars;
end
idx = [];
for k = 1:numel(mv)
    nm = mv{k};
    if iscell(nm), nm = nm{1}; end
    pos = find(strcmp(names, nm), 1);
    if ~isempty(pos), idx(end + 1) = pos; end
end
rest = setdiff(1:numel(names), idx);
ri = find(strcmp(names, ref), 1);
if isempty(ri)
    ri = numel(names);
end
if strcmpi(where, 'After')
    pos = find(rest == ri, 1) + 1;
else
    pos = find(rest == ri, 1);
end
if isempty(pos) || pos < 1, pos = 1; end
newidx = [rest(1:pos - 1), idx, rest(pos:end)];
T = T(:, newidx);
end
