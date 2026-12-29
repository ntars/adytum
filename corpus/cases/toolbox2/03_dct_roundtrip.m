A = [1 2; 3 4];
C = dct2(A);
B = idct2(C);
result = [C(1, 1), max(max(abs(B - A))) < 1e-9];
