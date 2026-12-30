function z = hilbert(x)
% HILBERT  Analytic signal of a real vector via the FFT.
x = x(:);
n = numel(x);
X = fft(x.');
h = zeros(1, n);
if rem(n, 2) == 0
  h(1) = 1;
  h(n / 2 + 1) = 1;
  h(2:n / 2) = 2;
else
  h(1) = 1;
  h(2:(n + 1) / 2) = 2;
end
z = ifft(X .* h);
z = z(:);
end
