function G = graph(A, B)
% GRAPH  Undirected graph descriptor from adjacency matrix or edge lists.
if nargin == 1
    M = double(A);
    n = size(M, 1);
else
    n = max([A(:); B(:)]);
    M = zeros(n, n);
    for k = 1:numel(A)
        M(A(k), B(k)) = 1;
        M(B(k), A(k)) = 1;
    end
end
G = struct('Type', 'graph', 'Adj', M, 'N', n);
end
