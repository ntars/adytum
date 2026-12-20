s = "a-b-c";
p = strsplit(s, "-");
j = strjoin(p, "+");
result = double(char(j));
