clf; plot([1 2 3], [2 1 4]); title('PDF Demo'); saveas('/tmp/adytum_io_47.pdf');
fid = fopen('/tmp/adytum_io_47.pdf', 'r'); raw = fread(fid, 8, 'uint8')'; fclose(fid);
fid2 = fopen('/tmp/adytum_io_47.pdf', 'r'); line = fgetl(fid2); fclose(fid2);
result = [double(strcmp(char(raw), '%PDF-1.4')), double(~isempty(strfind(line, 'PDF-1.4')))];
