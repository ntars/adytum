ok1 = abs(db2mag(20) - 10) < 1e-12;
ok2 = abs(mag2db(10) - 20) < 1e-12;
ok3 = abs(db2pow(10) - 10) < 1e-12;
ok4 = abs(pow2db(10) - 10) < 1e-12;
ok5 = abs(peak2rms([3 4]) - 4/sqrt(12.5)) < 1e-12;
result = double([ok1 ok2 ok3 ok4 ok5]);
