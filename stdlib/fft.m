function y = fft(x)
% Naive DFT (O(n^2)); sufficient for small signals.
n = numel(x);
y = complex(zeros(size(x)));
for k = 0:n-1
  acc = 0;
  for j = 0:n-1
    acc = acc + x(j+1) * exp(-2i*pi*k*j/n);
  end
  y(k+1) = acc;
end
end
