C = fft([1; 2; 3; 4]);
result = double(isequal(size(C), [4 1]));
