r = roots([1 -10 35 -50 24]);
result = max(abs(sort(real(r)) - [1; 2; 3; 4])) < 1e-10;
