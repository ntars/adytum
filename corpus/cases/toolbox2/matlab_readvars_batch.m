fid = fopen('/tmp/r3_rv.csv', 'w');
fprintf(fid, '1,2\n3,4\n');
fclose(fid);
[a, b] = readvars('/tmp/r3_rv.csv');
ok1 = numel(a) == 2 && a(1) == 1 && a(2) == 3;
ok2 = numel(b) == 2 && b(1) == 2 && b(2) == 4;
ok3 = size(a, 1) == 2 && size(b, 1) == 2;
result = double([ok1 ok2 ok3]);
