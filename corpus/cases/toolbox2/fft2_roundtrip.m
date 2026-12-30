A = [1 2; 3 4];
B = ifft2(fft2(A));
result = double(max(max(abs(B - A))) < 1e-12);
