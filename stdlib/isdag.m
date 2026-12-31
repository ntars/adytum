function tf = isdag(G)
% ISDAG  True when directed graph G is acyclic.
A = G.Adj;
n = size(A, 1);
indeg = sum(A, 1).';
q = find(indeg == 0);
seen = 0;
while ~isempty(q)
    v = q(1); q(1) = [];
    seen = seen + 1;
    for j = 1:n
        if A(v, j) ~= 0
            indeg(j) = indeg(j) - 1;
            if indeg(j) == 0
                q(end + 1) = j;
            end
        end
    end
end
tf = seen == n;
end
