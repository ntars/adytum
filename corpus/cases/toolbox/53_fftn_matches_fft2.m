Y = fftn([1 2; 3 4]); Z = fft2([1 2; 3 4]); result = abs(Y(1,1) - Z(1,1)) < 1e-12;
