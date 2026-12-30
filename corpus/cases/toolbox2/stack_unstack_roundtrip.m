T = table([1; 2], [10; 20], [100; 200], 'VariableNames', {'id', 'a', 'b'});
S = stack(T, {'a', 'b'});
W = unstack(S, 'Indicator', 'Data');
W2 = pivot(S, 'Indicator', 'Data');
result = [W.id', W.a', W.b', size(S, 1), size(W, 1), W2.b'];
