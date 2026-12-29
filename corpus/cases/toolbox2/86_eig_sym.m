A = [2 1; 1 2]; e = eig(A); result = round(sort(real(e))' * 1e4) / 1e4;
