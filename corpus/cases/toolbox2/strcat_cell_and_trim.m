c = strcat('a', {'b'}, 'c');
d = strcat({'x ', 'y'}, '!');
result = double(strcmp(c{1}, 'abc') && strcmp(d{1}, 'x!') && strcmp(d{2}, 'y!'));
