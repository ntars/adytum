function G = digraph(A, B)
% DIGRAPH  Directed graph descriptor from adjacency matrix or edge lists.
if nargin == 1
    M = double(A);
    n = size(M, 1);
else
    n = max([A(:); B(:)]);
    M = zeros(n, n);
    for k = 1:numel(A)
        M(A(k), B(k)) = 1;
    end
end
G = struct('Type', 'digraph', 'Adj', M, 'N', n);
end
