X = 1:3; Y = 1:2; Z = [1 2 3; 4 5 6]; result = round(interp2(X, Y, Z, [1.5 2.5], 1.5) * 1e6) / 1e6;
