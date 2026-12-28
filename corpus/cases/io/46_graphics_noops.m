clf; plot(1:3); colormap('jet'); colorbar; box on; zlabel('z'); yyaxis left;
saveas('/tmp/adytum_io_46.svg');
fid=fopen('/tmp/adytum_io_46.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, '<polyline')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid); result = n;
