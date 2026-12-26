[t, y] = ode45(@(t, y) [y(2); -y(1)], [0 2*pi], [1; 0]); result = round(y(end, :) * 1e4) / 1e4;
