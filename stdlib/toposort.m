function order = toposort(G)
% TOPOSORT  Topological ordering of a DAG.
A = G.Adj;
n = size(A, 1);
indeg = sum(A, 1).';
q = find(indeg == 0);
order = [];
while ~isempty(q)
    v = q(1); q(1) = [];
    order(end + 1, 1) = v;
    for j = 1:n
        if A(v, j) ~= 0
            indeg(j) = indeg(j) - 1;
            if indeg(j) == 0
                q(end + 1) = j;
            end
        end
    end
end
if numel(order) ~= n
    error('Adytum:InvalidArgument', 'toposort: graph contains a cycle');
end
end
