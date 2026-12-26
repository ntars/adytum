[t, y] = ode45(@(t, y) t, [0 1], 0); result = round(y(end) * 1e6) / 1e6;
