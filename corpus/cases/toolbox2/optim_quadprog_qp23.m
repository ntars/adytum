H = [4 0; 0 2]; f = [-4; -2];
[x2, f2, e2] = quadprog(H, f, [], [], [], [], [], []);
H = [2 0; 0 2]; f = [-2; -2];
[x3, f3, e3] = quadprog(H, f, [1 1], 1, [], [], [], []);
result = [round(x2(1)*1e9)/1e9, round(x2(2)*1e9)/1e9, round(f2*1e9)/1e9, round(x3(1)*1e9)/1e9, round(x3(2)*1e9)/1e9, round(f3*1e9)/1e9, double(e2 == 1), double(e3 == 1)];
