[t, y] = ode45(@(t, y) -y, [0 1], 1); result = round(abs(y(end) - exp(-1)) * 1e6) / 1e6;
