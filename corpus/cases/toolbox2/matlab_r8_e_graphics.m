% R8 E wave graphics handles and properties (E16-E36).
ok = zeros(1, 12);
f = figure('Visible', 'off');
% E16/E19/E28 figure Visible, Colormap, Children
plot(1:3);
ok(1) = ~isempty(get(f, 'Visible'));
colormap(gray(4));
ok(2) = isequal(size(get(f, 'Colormap')), [4 3]);
ok(3) = numel(get(f, 'Children')) >= 1;
% E17 axes ZLabel handle
hz = zlabel('Z');
ok(4) = ishandle(hz) && strcmp(get(gca, 'ZLabel').String, 'Z');
% E26/E29/E31/E32 axes and line properties
hl = plot(1:2);
set(hl, 'Tag', 'mytag');
set(gca, 'Visible', 'off');
set(gca, 'XTickLabel', {'a', 'b', 'c'});
ok(11) = strcmp(get(hl, 'Tag'), 'mytag') && strcmp(get(gca, 'Visible'), 'off') && ...
         strcmp(get(gca, 'XDir'), 'x') && ~isempty(get(gca, 'XTickLabel'));
% E36 figure Position round-trip
set(f, 'Position', [0.1 0.1 0.8 0.8]);
ok(12) = isequal(get(f, 'Position'), [0.1 0.1 0.8 0.8]);
% E20/E21/E22 object handles on a fresh figure
f2 = figure('Visible', 'off');
hs = scatter([1 2], [3 4]);
ok(5) = ishandle(hs) && isequal(get(hs, 'XData'), [1 2]);
f3 = figure('Visible', 'off');
h3 = plot3(1:3, 2:4, 3:5);
ok(6) = isequal(get(h3, 'ZData'), [3 4 5]);
f4 = figure('Visible', 'off');
hi = imagesc(magic(4));
ok(7) = isequal(get(hi, 'CData'), magic(4));
% E23/E24/E35 text, rectangle, annotation handles and E27 FontSize
f5 = figure('Visible', 'off');
ht = text(1, 2, 'hi');
ok(8) = ishandle(ht) && strcmp(get(ht, 'String'), 'hi');
hr = rectangle('Position', [0 0 1 1]);
ha = annotation('textbox', [0.5 0.5 0.1 0.1], 'String', 'x');
ok(9) = ishandle(hr) && ishandle(ha);
set(ht, 'FontSize', 14);
ok(10) = get(ht, 'FontSize') == 14;
close all;
result = double(ok);
