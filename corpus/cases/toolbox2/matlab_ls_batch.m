fid = fopen('/tmp/r3_ls_test.txt', 'w');
fprintf(fid, 'x');
fclose(fid);
s = ls('/tmp/r3_ls_test.txt');
ok1 = strcmp(strtrim(s), 'r3_ls_test.txt');
s2 = ls('/tmp/r3_ls_test.*');
ok2 = strcmp(strtrim(s2), 'r3_ls_test.txt');
ok3 = numel(s) > 0;
result = double([ok1 ok2 ok3]);
