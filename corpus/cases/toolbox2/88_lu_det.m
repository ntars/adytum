A = [1 2; 3 4]; [L, U] = lu(A); result = [round(L(2, 1) * 1e4) / 1e4, round(U(1, 1) * 1e4) / 1e4];
