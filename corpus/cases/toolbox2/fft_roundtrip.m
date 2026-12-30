x = [1 -1 2 0.5 3];
y = ifft(fft(x));
result = double(max(abs(y - x)) < 1e-12);
