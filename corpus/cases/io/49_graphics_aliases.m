clf; boxplot([1 2 3 4 5]);
saveas('/tmp/adytum_io_49.svg');
fid=fopen('/tmp/adytum_io_49.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<rect')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid);
result = [n, exist('contour3'), exist('histogram'), exist('quiver'), exist('scatter3')];
