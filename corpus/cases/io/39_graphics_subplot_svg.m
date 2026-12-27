figure; subplot(1,2,2); plot(1:5); saveas('/tmp/adytum_io_39.svg');
fid=fopen('/tmp/adytum_io_39.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, 'stroke="#222222"')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
