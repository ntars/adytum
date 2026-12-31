ok1 = abs(juliandate(datetime('2000-01-01 12:00:00')) - 2451545) < 1e-6;
ok2 = abs(juliandate(730486) - 2451544.5) < 1e-6;
A = magic(4) / 16;
ok3 = abs(ssim(A, A) - 1) < 1e-12;
ok4 = ssim(A, 2*A) < 1;
result = double([ok1 ok2 ok3 ok4]);
