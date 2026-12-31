function d = degree(G)
% DEGREE  Node degrees of a graph descriptor.
A = G.Adj;
if strcmp(G.Type, 'digraph')
    d = sum(A, 2) + sum(A, 1)';
else
    d = sum(A, 2);
end
end
