figure; plot3([1 2 3], [1 4 2], [0 1 0]); saveas('/tmp/adytum_io_41.svg');
fid=fopen('/tmp/adytum_io_41.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
