f = fopen('/tmp/adytum_io_12.txt', 'w');
fprintf(f, 'ab\ncd');
fclose(f);
f = fopen('/tmp/adytum_io_12.txt', 'r');
a = fgetl(f);
b = fgetl(f);
c = fgetl(f);
fclose(f);
result = [double(a), 0, double(b), c];
