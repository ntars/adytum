A = [1 2; 3 4];
ok1 = abs(mean2(A) - 2.5) < 1e-12;
ok2 = abs(std2(A) - sqrt(5/3)) < 1e-12;
ok3 = abs(corr2(A, A) - 1) < 1e-12;
ok4 = immse(A, A) == 0;
ok5 = isinf(psnr(A, A));
result = double([ok1 ok2 ok3 ok4 ok5]);
