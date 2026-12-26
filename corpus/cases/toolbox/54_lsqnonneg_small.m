A = [1 0; 0 1; 1 1]; b = [1; 2; 0.5]; x = lsqnonneg(A, b); result = round(x' * 1e6) / 1e6;
