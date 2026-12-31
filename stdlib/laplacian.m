function L = laplacian(G)
% LAPLACIAN  Graph Laplacian matrix D - A.
A = G.Adj;
L = diag(sum(A, 2)) - A;
end
