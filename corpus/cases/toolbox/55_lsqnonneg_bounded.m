A = [1 1; 1 2; 1 3]; b = [-1; 0; 1]; x = lsqnonneg(A, b); result = round(x' * 1e6) / 1e6;
