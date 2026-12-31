G = graph([0 1 0; 1 0 1; 0 1 0]);
L = laplacian(G);
ok1 = max(max(abs(L - [1 -1 0; -1 2 -1; 0 -1 1]))) == 0;
ok2 = max(abs(sum(L, 2))) < 1e-12;
ok3 = trace(L) == 4;
T = timetable(1:3, [1; 2; 3]);
ok4 = istimetable(T) && ~istimetable(1);
result = double([ok1 ok2 ok3 ok4]);
