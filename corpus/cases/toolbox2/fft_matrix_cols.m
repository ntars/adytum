A = [1 2; 3 4];
F = fft(A);
c1 = fft(A(:, 1));
c2 = fft(A(:, 2));
result = double(isequal(size(F), [2 2]) && max(abs(F(:, 1) - c1)) < 1e-10 && max(abs(F(:, 2) - c2)) < 1e-10);
