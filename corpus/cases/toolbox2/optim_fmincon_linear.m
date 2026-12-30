[x2, f2, e2] = fmincon(@(x) (x-2)^2, 0, [], [], [], [], 0, 1);
[x3, f3, e3] = fmincon(@(x) (x(1)-0.3)^2 + (x(2)-0.7)^2, [0.5; 0.5], [], [], [1 1], 1);
result = [round(x2*1e6)/1e6, round(x3(1)*1e6)/1e6, round(x3(2)*1e6)/1e6, double(e2 == 1), double(e3 == 1)];
