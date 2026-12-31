wavwrite([0 0.5 -0.5 0], 8000, '/tmp/r3_legacy.wav');
[y, fs] = wavread('/tmp/r3_legacy.wav');
ok1 = fs == 8000;
ok2 = numel(y) == 4;
ok3 = abs(y(2) - 0.5) < 1e-3;
wavplay(y, fs);
ok4 = 1;
result = double([ok1 ok2 ok3 ok4]);
