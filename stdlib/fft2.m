function Y = fft2(A)
% FFT2  2-D discrete Fourier transform (FFT along columns then rows).
    [m, n] = size(A);
    Y = zeros(m, n);
    for j = 1:n
        Y(:, j) = fft(A(:, j));
    end
    for i = 1:m
        Y(i, :) = fft(Y(i, :));
    end
end
