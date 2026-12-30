r = regexp('key=abc123', 'key=(?<k>[a-z]+)', 'names');
result = double(strcmp(class(r), 'struct') && strcmp(r.k, 'abc'));
