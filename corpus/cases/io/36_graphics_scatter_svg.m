figure; scatter(1:4, [1 4 2 3]); saveas('/tmp/adytum_io_36.svg');
fid=fopen('/tmp/adytum_io_36.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<circle')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
