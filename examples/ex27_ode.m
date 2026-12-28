f = @(t, y) -y;
[t, y] = ode45(f, [0 1], 1);
result = round(y(end) * 1000) / 1000;
