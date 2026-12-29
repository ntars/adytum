x = fft([1 2 3 4]); result = round([real(x(1)), real(x(2)), imag(x(2))] * 1e4) / 1e4;
