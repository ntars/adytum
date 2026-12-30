C = textscan(sprintf('1 2\n3 4\n'), '%f %f');
C2 = textscan(sprintf('a,b\nc,d\n'), '%s %s', 'Delimiter', ',');
result = [C{1}', C{2}', double(strcmp(C2{1}{1}, 'a')), double(strcmp(C2{2}{2}, 'd'))];
