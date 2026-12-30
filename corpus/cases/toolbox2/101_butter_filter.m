[b, a] = butter(2, 0.25);
H = freqz(b, a, 5);
result = [round(b(1) * 1e4) / 1e4, round(b(2) * 1e4) / 1e4, round(abs(H(2)) * 1e4) / 1e4, round(abs(H(5)) * 1e4) / 1e4];
