S = sqrtm([4 0; 0 9]);
b = fir1(4, 0.5);
H = freqz(b, 1, 8);
result = [S(1, 1), S(2, 2), numel(b), round(abs(H(1)) * 1e6) / 1e6, round(abs(H(2)) * 1e4) / 1e4];
