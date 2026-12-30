function P = periodogram(x)
% PERIODOGRAM  Power spectral density estimate via the FFT.
x = x(:);
n = numel(x);
X = fft(x(:).');
P = (abs(X) .^ 2) / n;
end
