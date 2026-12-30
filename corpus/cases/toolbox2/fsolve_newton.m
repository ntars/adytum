[x, fv, ef] = fsolve(@(x) [x(1)^2 + x(2)^2 - 1; x(1) - x(2)], [1 1], optimset('TolFun', 1e-12));
y = fsolve(@(x) [x(1) + x(2) + x(3) - 3; x(1) - x(2); x(2) - x(3)], [0 0 0]);
result = [round(x(1) * 1e6), round(x(2) * 1e6), ef, double(norm(fv, inf) < 1e-10), round(y(1) * 1e8), round(y(2) * 1e8), round(y(3) * 1e8)];
