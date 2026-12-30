o = optimset('TolX', 1e-9, 'MaxIter', 50);
oo = optimoptions('fmincon', 'TolX', 1e-8);
q1 = quad(@(x) x.^2, 0, 1);
q2 = quad(@(x) sin(x), 0, pi);
result = [o.TolX, o.MaxIter, oo.TolX, double(strcmp(oo.SolverName, 'fmincon')), round(q1*1e9)/1e9, round(q2*1e9)/1e9];
