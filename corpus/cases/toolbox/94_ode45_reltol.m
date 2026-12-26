[t, y] = ode45(@(t, y) -y, [0 2], 1, 'RelTol', 1e-6, 'AbsTol', 1e-9); result = round(y(end) * 1e6) / 1e6;
