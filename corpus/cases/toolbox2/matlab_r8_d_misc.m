% R8 D wave: Line default LineWidth 0.5, dir includes '.' and '..' (D01, D03).
ok = zeros(1, 2);
f = figure('Visible', 'off');
h = plot(1:3);
ok(1) = get(h, 'LineWidth') == 0.5;
close(f);
d = dir('.');
names = {d.name};
ok(2) = any(strcmp(names, '.')) && any(strcmp(names, '..'));
result = double(ok);
