function T = convertvars(T, vars, datatype)
% CONVERTVARS  Convert selected table variables to a target class.
if ischar(vars)
    vars = {vars};
elseif isstring(vars)
    tmp = {};
    for k = 1:numel(vars), tmp{end + 1} = char(vars(k)); end
    vars = tmp;
end
for k = 1:numel(vars)
    nm = vars{k};
    if iscell(nm), nm = nm{1}; end
    col = T.(nm);
    T.(nm) = feval(datatype, col);
end
end
