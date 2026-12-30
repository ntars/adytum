H = [2 0; 0 2]; f = [1; 0];
[x, fv, ef] = quadprog(H, f, [], [], [1 1], 1, [0; 0], []);
result = [round(x(1)*1e9)/1e9, round(x(2)*1e9)/1e9, round(fv*1e9)/1e9, double(ef == 1)];
