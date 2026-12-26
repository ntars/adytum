[t, y] = ode23(@(t, y) y, [0 1], 1); result = round(y(end) * 1e2) / 1e2;
