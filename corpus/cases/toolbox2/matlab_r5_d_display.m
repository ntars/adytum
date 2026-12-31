% R5 D wave: datetime display, %g exponent, error location/stack/report/identifier, handle class.
d = datetime(2020, 1, 15);
ok1 = strcmp(char(d), '15-Jan-2020 00:00:00') && strcmp(d.Format, 'dd-MMM-uuuu HH:mm:ss');
s = sprintf('%g|%.4g|%.10g', 1e-5, 10000, 1e-10);
ok2 = strcmp(s, '1e-05|1e+04|1e-10');
try
  error('plain message');
catch e
  ok3 = isempty(e.identifier) && strcmp(e.message, 'plain message');
end
try
  r5_d_helper(3);
catch e
  rp = getReport(e);
  ok4 = e.stack(1).line > 1 && strcmp(e.stack(1).name, 'r5_d_helper') && numel(e.stack) == 2;
  ok5 = contains(rp, 'r5_d_helper') && contains(rp, 'boom 3') && contains(rp, 'Error in');
  ok6 = contains(e.stack(1).file, 'matlab_r5_d_display.m');
end
f = figure('Visible', 'off');
h = plot(1:3);
ax = gca();
cb = colorbar();
ok7 = strcmp(class(h), 'Line') && strcmp(class(ax), 'Axes') && strcmp(class(cb), 'ColorBar') && isgraphics(h) && ishandle(h);
close(f);
result = [ok1 ok2 ok3 ok4 ok5 ok6 ok7];

function r5_d_helper(x)
  y = x + 1;
  error('X:deep', 'boom %d', x);
end
