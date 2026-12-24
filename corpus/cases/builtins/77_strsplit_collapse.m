% Self-authored case: strsplit default whitespace and delimiter collapsing.
a = strsplit('a b  c');
b = strsplit('  a b  ');
c = strsplit('a,b,,c', ',');
d = strsplit('a,b,,c', ',', 'CollapseDelimiters', false);
result = [numel(a), numel(b), numel(c), numel(d), strcmp(a{3}, 'c'), strcmp(d{3}, '')];
