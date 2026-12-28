function tf = isstrprop(str, category)
% ISSTRPROP  Logical array marking characters of the given class.
%   Categories: digit, alpha, alphanum, lower, upper, wspace.
cat = lower(category);
n = numel(str);
tf = false(1, n);
for k = 1:n
    c = str(k);
    if strcmp(cat, 'digit')
        tf(k) = c >= '0' && c <= '9';
    elseif strcmp(cat, 'alpha')
        tf(k) = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z');
    elseif strcmp(cat, 'alphanum')
        tf(k) = (c >= '0' && c <= '9') || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z');
    elseif strcmp(cat, 'lower')
        tf(k) = c >= 'a' && c <= 'z';
    elseif strcmp(cat, 'upper')
        tf(k) = c >= 'A' && c <= 'Z';
    elseif strcmp(cat, 'wspace')
        tf(k) = c == ' ' || c == sprintf('\t') || c == sprintf('\n');
    else
        error('Adytum:InvalidArgument', 'isstrprop: unsupported category');
    end
end
end
