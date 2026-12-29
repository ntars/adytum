r = cnte();
[a, b] = cnte();
f = figure('Visible', 'off');
m = containers.Map();
result = [r, a, b, double(isobject(m)), double(isobject(3)), double(ishandle(f)), double(isgraphics(f)), double(ishandle(99))];

function [p, q] = cnte()
p = nargout;
q = 0;
end
