r = roots([1 -6 11 -6]);
result = max(abs(sort(real(r)) - [1; 2; 3])) < 1e-10;
