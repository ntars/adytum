f = fopen('/tmp/adytum_io_06.txt', 'w');
fprintf(f, 'line1\nline2\n');
fclose(f);
f = fopen('/tmp/adytum_io_06.txt', 'r');
a = fgetl(f);
b = fgetl(f);
c = fgetl(f);
fclose(f);
result = [double(a), 0, double(b), c];
