f = [tempname() '.eps'];
figure('Visible', 'off');
plot(1:9);
print(gcf, f, '-deps');
s = fileread(f);
g = [tempname() '.svg'];
exportgraphics(gcf, g);
t = fileread(g);
result = [double(strncmp(s, '%!PS-Adobe', 10)), double(~isempty(strfind(s, 'showpage'))), double(~isempty(strfind(t, '<svg')))];
