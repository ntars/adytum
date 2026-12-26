A = [1 2; 3 4]; B = real(ifft2(fft2(A))); result = round(B(:)' * 1e6) / 1e6;
