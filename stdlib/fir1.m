function b = fir1(n, Wn)
% FIR1  FIR low-pass filter of order n (Hamming window, Wn in (0, 1)).
m = n / 2;
k = 0:n;
h = sin(pi * Wn * (k - m)) ./ (pi * (k - m));
h(m + 1) = Wn;
w = 0.54 - 0.46 * cos(2 * pi * k / n);
b = h .* w;
b = b / sum(b);
end
