function celldisp(c, name)
% CELLDISP  Display the contents of each cell element.
if nargin < 2
    name = 'c';
end
for k = 1:numel(c)
    fprintf('%s{%d} =\n', name, k);
    disp(c{k});
end
end
