Y = fft2([1 2; 3 4]); result = round([real(Y(:))' imag(Y(:))'] * 1e6) / 1e6;
