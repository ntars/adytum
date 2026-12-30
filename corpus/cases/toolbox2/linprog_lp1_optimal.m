[x, fv, ef, out] = linprog([-1;-2], [1 1; 1 0; 0 1], [4; 2; 3]);
result = [x', fv, ef, double(strcmp(out.algorithm, 'two-phase-simplex')), double(out.iterations > 0)];
