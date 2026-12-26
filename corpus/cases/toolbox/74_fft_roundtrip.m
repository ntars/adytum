x = [1 -1 2 0.5]; y = real(ifft(fft(x))); result = round(y * 1e6) / 1e6;
