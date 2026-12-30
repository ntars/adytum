p = poly([1 2 3]);
q = poly(diag([2 3 5]));
result = max(abs(p - [1 -6 11 -6])) < 1e-10 && max(abs(q - [1 -10 31 -30])) < 1e-10;
