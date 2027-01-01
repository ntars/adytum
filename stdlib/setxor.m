function [c, ia, ib] = setxor(a, b)
% SETXOR  Values appearing in a or b but not both (sorted).
if iscell(a) || iscell(b) || isstring(a) || isstring(b)
    ca = to_cellstr(a);
    cb = to_cellstr(b);
    out = {};
    for i = 1:numel(ca)
        if ~any(strcmp(ca{i}, cb)) && ~any(strcmp(ca{i}, out))
            out{end + 1} = ca{i};
        end
    end
    for j = 1:numel(cb)
        if ~any(strcmp(cb{j}, ca)) && ~any(strcmp(cb{j}, out))
            out{end + 1} = cb{j};
        end
    end
    out = sort(out);
    c = reshape(out, numel(out), 1);
    ia = [];
    ib = [];
    return;
end
a = a(:);
b = b(:);
c = [];
ia = [];
ib = [];
for i = 1:numel(a)
    if ~any(a(i) == b) && ~any(a(i) == c)
        c(end + 1) = a(i);
        ia(end + 1) = i;
    end
end
for j = 1:numel(b)
    if ~any(b(j) == a) && ~any(b(j) == c)
        c(end + 1) = b(j);
        ib(end + 1) = j;
    end
end
c = sort(c);
end

function out = to_cellstr(x)
if iscell(x)
    out = x(:)';
elseif isstring(x)
    out = cell(1, numel(x));
    for k = 1:numel(x)
        out{k} = char(x(k));
    end
elseif ischar(x)
    out = {x};
else
    error('Adytum:InvalidOperand', 'invalid comparison operands');
end
end
