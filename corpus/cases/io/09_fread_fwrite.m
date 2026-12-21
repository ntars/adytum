data = [65 66 67];
f = fopen('/tmp/adytum_io_09.bin', 'w');
fwrite(f, data);
fclose(f);
f = fopen('/tmp/adytum_io_09.bin', 'r');
read_back = fread(f);
fclose(f);
result = read_back';