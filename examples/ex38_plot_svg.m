clf; plot(1:5); saveas('/tmp/adytum_ex38.svg');
fid = fopen('/tmp/adytum_ex38.svg', 'r'); s = fread(fid, Inf, 'uint8')'; fclose(fid);
result = double(~isempty(strfind(char(s), '<svg')));
