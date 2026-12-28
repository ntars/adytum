clf; plot(1:3); title('Headless'); drawnow;
f = figure('Visible', 'off');
saveas('/tmp/adytum_io_48.svg');
fid = fopen('/tmp/adytum_io_48.svg', 'r'); line = fgetl(fid); fclose(fid);
result = [double(~isempty(strfind(line, '<svg'))), f];
