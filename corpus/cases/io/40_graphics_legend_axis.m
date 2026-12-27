figure; plot(1:3); legend('abc'); xlim([0 10]); ylim([0 5]); saveas('/tmp/adytum_io_40.svg');
fid=fopen('/tmp/adytum_io_40.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, 'abc')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
