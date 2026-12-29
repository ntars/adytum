f = [tempname() '.txt'];
fid = fopen(f, 'w');
fprintf(fid, '1,2\n3,4\n');
fclose(fid);
M = dlmread(f);
x = betainv(0.6875, 2, 3);
result = [M(1, 1), M(1, 2), M(2, 1), M(2, 2), abs(x - 0.5) < 1e-6];
