[s, o] = system('printf hi');
[s2, o2] = system('exit 3');
[su, ou] = unix('printf u');
result = [s, s2, double(strcmp(o, 'hi')), double(isempty(o2)), su, double(strcmp(ou, 'u'))];
