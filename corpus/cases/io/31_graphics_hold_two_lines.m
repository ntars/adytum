figure; plot(1:3, [1 2 3]); hold('on'); plot(1:3, [3 2 1]); saveas('/tmp/adytum_io_31.svg');
fid=fopen('/tmp/adytum_io_31.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
