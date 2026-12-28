d = datetime('2026-01-01');
c = categorical({'a', 'b'});
result = double([strcmp(class(d), 'datetime'), isa(d, 'datetime'), strcmp(class(c), 'categorical'), isa(c, 'categorical')]);
