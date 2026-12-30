[x, fv, ef] = linprog([-0.75; 20; -0.5; 6], [0.25 -8 -1 9; 0.5 -12 -0.5 3; 0 0 1 0], [0; 0; 1]);
result = [round(x'*1e9)/1e9, round(fv*1e9)/1e9, ef];
