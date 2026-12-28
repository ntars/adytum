j = jsonencode(struct('a', 1, 'b', 'x'));
d = jsondecode(j);
result = [d.a, double(strcmp(d.b, 'x'))];
