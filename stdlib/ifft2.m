function Y = ifft2(A)
% IFFT2  2-D inverse discrete Fourier transform.
    [m, n] = size(A);
    Y = zeros(m, n);
    for j = 1:n
        Y(:, j) = ifft(A(:, j));
    end
    for i = 1:m
        Y(i, :) = ifft(Y(i, :));
    end
end
