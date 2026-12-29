A = [4 1; 1 3]; B = inv(A); result = round([B(1, 1), B(2, 2)] * 1e6) / 1e6;
