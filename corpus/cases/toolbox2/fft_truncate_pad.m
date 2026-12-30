a = fft([1 2 3 4 5], 4);
b = fft([1 2 3 4], 8);
result = double(isequal(size(a), [1 4]) && isequal(size(b), [1 8]));
