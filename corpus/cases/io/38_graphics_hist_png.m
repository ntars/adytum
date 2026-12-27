figure; hist([1 2 2 3 3 3 4 4 4 4], 4); saveas('/tmp/adytum_io_38.png');
fid=fopen('/tmp/adytum_io_38.png','r'); b=fread(fid, 8, 'uint8'); fclose(fid); result = b';
