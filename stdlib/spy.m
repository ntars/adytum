function h = spy(S)
% SPY  Visualize sparsity pattern of a matrix.
[i, j] = find(full(S));
h = plot(i, j, '.');
end
