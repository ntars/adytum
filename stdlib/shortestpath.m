function path = shortestpath(G, s, t)
% SHORTESTPATH  Shortest path between two nodes (unweighted).
D = distances(G);
if isinf(D(s, t))
    path = [];
    return;
end
path = [s];
cur = s;
while cur ~= t
    n = size(G.Adj, 1);
    nxt = 0;
    for j = 1:n
        if G.Adj(cur, j) ~= 0 && D(cur, j) > 0 && D(j, t) + 1 == D(cur, t)
            nxt = j;
            break;
        end
    end
    if nxt == 0
        path = [];
        return;
    end
    path(end + 1) = nxt;
    cur = nxt;
end
end
