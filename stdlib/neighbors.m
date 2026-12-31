function nb = neighbors(G, node)
% NEIGHBORS  Neighbor node indices of a node.
A = G.Adj;
n = size(A, 1);
v = [];
for j = 1:n
    if A(node, j) ~= 0 || A(j, node) ~= 0
        v(end + 1) = j;
    end
end
nb = v;
end
