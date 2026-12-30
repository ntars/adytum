[b, a] = cheby1(4, 1, 0.3);
H = freqz(b, a, 3);
L = logm(expm([0 1; 0 0]));
result = [round(abs(H(1)) * 1e4) / 1e4, round(L(1, 2) * 1e6) / 1e6, round(L(2, 2) * 1e6) / 1e6];
