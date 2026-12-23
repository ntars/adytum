f = fopen("/tmp/adytum_io_14.bin", "w");
n = fwrite(f, [1 2 300], "uint16");
fclose(f);
f = fopen("/tmp/adytum_io_14.bin", "r");
a = fread(f, 3, "uint16");
fclose(f);
result = [n, a'];
