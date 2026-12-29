x = [1 2 3 4]; y = ifft(fft(x)); result = round(max(abs(y - x)) * 1e6) / 1e6;
