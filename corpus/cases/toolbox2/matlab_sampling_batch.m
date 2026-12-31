ok1 = max(abs(downsample([1 2 3 4 5 6], 2) - [1 3 5])) == 0;
ok2 = max(abs(upsample([1 2], 3).' - [1 0 0 2 0 0])) == 0;
ok3 = max(abs(decimate([1 2 3 4], 2) - [1 3])) == 0;
y = upfirdn([1 2], [1 1], 2, 1);
ok4 = y(1) == 1 && y(2) == 1 && y(3) == 2 && y(4) == 2;
result = double([ok1 ok2 ok3 ok4]);
