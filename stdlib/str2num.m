function x = str2num(s)
% STR2NUM  Convert a text numeric expression (e.g. '[1 2 3]') to a value.
if ~ischar(s)
    if isstring(s)
        s = char(s);
    else
        error('Adytum:InvalidArgument', 'str2num: expected a char or string');
    end
end
t = strtrim(s);
if isempty(t)
    x = [];
    return;
end
if numel(t) >= 2 && t(1) == '[' && t(end) == ']'
    inner = strtrim(t(2:end-1));
    inner = strrep(inner, ',', ' ');
    parts = strsplit(inner, ' ');
    vals = [];
    for k = 1:numel(parts)
        p = strtrim(parts{k});
        if ~isempty(p)
            v = str2double(p);
            if isnan(v) && ~strcmpi(p, 'NaN')
                warning('Adytum:InvalidProperty', 'str2num: unable to parse numeric expression');
                x = [];
                return;
            end
            vals(end+1) = v;
        end
    end
    x = vals;
    return;
end
v = str2double(t);
if isnan(v) && ~strcmpi(t, 'NaN')
    warning('Adytum:InvalidProperty', 'str2num: unable to parse numeric expression');
    x = [];
else
    x = v;
end
end
