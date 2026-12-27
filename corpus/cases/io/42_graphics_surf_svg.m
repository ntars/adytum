figure; surf(eye(3)); saveas('/tmp/adytum_io_42.svg');
fid=fopen('/tmp/adytum_io_42.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
