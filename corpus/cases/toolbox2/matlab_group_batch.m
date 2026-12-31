[G, ID] = findgroups([1 1 2 2 2]);
ok1 = max(abs(G.' - [1 1 2 2 2])) == 0 && max(abs(ID.' - [1 2])) == 0;
R = splitapply(@sum, [10 20 30 40 50], G);
ok2 = max(abs(R.' - [30 120])) == 0;
R2 = splitapply(@mean, [10 20 30 40 50], G);
ok3 = abs(R2(1) - 15) < 1e-12 && abs(R2(2) - 40) < 1e-12;
G2 = findgroups([5 5 5]);
ok4 = max(G2) == 1 && numel(G2) == 3;
result = double([ok1 ok2 ok3 ok4]);
