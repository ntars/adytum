figure; plot(1:3); title('T'); sgtitle('Big'); a = gca();
saveas('/tmp/adytum_io_43.svg');
fid=fopen('/tmp/adytum_io_43.svg','r'); n=0; line=fgetl(fid);
while ischar(line)
  if ~isempty(strfind(line, 'Big')), n = n + 1; end
  line = fgetl(fid);
end
fclose(fid);
result = [n, double(strcmp(a.Type, 'axes')), a.Children];
