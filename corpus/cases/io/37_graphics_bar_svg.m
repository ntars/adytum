figure; bar([3 1 4]); saveas('/tmp/adytum_io_37.svg');
fid=fopen('/tmp/adytum_io_37.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, 'fill="#1f77b4"')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
