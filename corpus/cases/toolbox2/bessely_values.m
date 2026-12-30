y0 = bessely(0, 1);
y1 = bessely(1, 1);
y2 = bessely(2, 1);
result = [round(y0 * 1e9) / 1e9, round(y1 * 1e9) / 1e9, round(y2 * 1e9) / 1e9];
