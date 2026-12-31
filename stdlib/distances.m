function D = distances(G)
% DISTANCES  All-pairs shortest path distances (unweighted).
A = G.Adj;
n = size(A, 1);
D = Inf(n, n);
for i = 1:n
    D(i, i) = 0;
    for j = 1:n
        if i ~= j && A(i, j) ~= 0
            D(i, j) = 1;
        end
    end
end
for k = 1:n
    for i = 1:n
        for j = 1:n
            if D(i, k) + D(k, j) < D(i, j)
                D(i, j) = D(i, k) + D(k, j);
            end
        end
    end
end
end
