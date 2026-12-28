clf; contour([1 2 1; 2 4 2; 1 2 1]); imagesc([1 2; 3 4]);
saveas('/tmp/adytum_io_45.svg');
fid=fopen('/tmp/adytum_io_45.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
