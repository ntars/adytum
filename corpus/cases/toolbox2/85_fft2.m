A = [1 2; 3 4]; B = fft2(A); C = ifft2(B); result = round(max(max(abs(C - A))) * 1e6) / 1e6;
