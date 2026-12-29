s = strrep('a-b-c', '-', '+'); result = [strcmp(s, 'a+b+c'), numel(strsplit('a,b,c', ','))];
