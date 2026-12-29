s = 'hello world';
a = upper(s);
b = strrep(s, 'world', 'adytum');
c = strsplit(s, ' ');
d = numel(strfind(s, 'o'));
result = [strcmp(a(1:5), 'HELLO'), strcmp(b(7:12), 'adytum'), numel(c), d];
