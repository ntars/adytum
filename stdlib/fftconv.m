function y = fftconv(x, y)
% FFTCONV  Convolution using FFT.
a = x(:).';
b = y(:).';
n = numel(a) + numel(b) - 1;
N = 2^nextpow2(n);
c = ifft(fft(a, N) .* fft(b, N));
y = real(c(1:n));
end
