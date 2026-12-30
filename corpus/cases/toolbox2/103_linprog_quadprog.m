[x, fv] = linprog([-1 -2], [1 1; 1 0; 0 1], [3; 2; 2]);
[xq, fq] = quadprog([2 0; 0 2], [-2; -4], [1 1], [3]);
result = [x(1), x(2), fv, xq(1), xq(2), round(fq * 1e4) / 1e4];
