s = "hello";
a = startsWith(s, "he");
b = endsWith(s, "lo");
c = strrep(s, "l", "L");
d = upper(s);
result = [a, b, double(char(c)), double(char(d))];
