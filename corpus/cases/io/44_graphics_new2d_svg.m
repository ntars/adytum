clf; loglog([1 2 3], [1 10 100]); stem([1 2 3], [1 3 2]); stairs([1 2 3], [3 2 1]);
area([1 3 2]); errorbar([1 2 3], [1 2 3]); barh([2 4 1]);
saveas('/tmp/adytum_io_44.svg');
fid=fopen('/tmp/adytum_io_44.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
