c = integral3(@(x,y,z) 0*x + 0*y + 0*z + 1, 0, 1, 0, 1, 0, 1);
d = integral3(@(x,y,z) x + y + z, 0, 1, 0, 1, 0, 1);
result = [round(c * 1e9) / 1e9, round(d * 1e9) / 1e9];
