function [G, ID] = findgroups(x)
% FINDGROUPS  Group indices from grouping vector.
x = x(:);
ID = unique(x);
G = zeros(size(x));
for i = 1:numel(x)
    G(i) = find(ID == x(i), 1);
end
end
