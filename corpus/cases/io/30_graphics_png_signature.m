figure; plot([0 1 2], [0 1 4]); saveas('/tmp/adytum_io_30.png');
fid=fopen('/tmp/adytum_io_30.png','r'); b=fread(fid, 8, 'uint8'); fclose(fid);
result = b';
