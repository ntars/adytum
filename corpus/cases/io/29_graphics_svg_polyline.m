figure; plot(1:5, [1 4 9 16 25]); title('demo'); saveas('/tmp/adytum_io_29.svg');
fid=fopen('/tmp/adytum_io_29.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
