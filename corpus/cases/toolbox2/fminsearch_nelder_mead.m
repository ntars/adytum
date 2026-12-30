[x, fv, ef, out] = fminsearch(@(x) 100*(x(2)-x(1)^2)^2 + (1-x(1))^2, [-1.2 1]);
y = fminsearch(@(x) (x(1)-3)^2 + (x(2)+2)^2, [0 0]);
z = fminsearch(@(x) (x-5)^2 + 1, 0);
u = fminunc(@(x) 100*(x(2)-x(1)^2)^2 + (1-x(1))^2, [-1.2 1]);
result = [round(x(1)*1e6), round(x(2)*1e6), double(fv < 1e-6), ef, round(y(1)*1e6), round(y(2)*1e6), round(z*1e6), round(u(1)*1e6), round(u(2)*1e6), double(out.iterations > 0)];
