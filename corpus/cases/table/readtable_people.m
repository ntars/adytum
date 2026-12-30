T = readtable('corpus/cases/table/people.csv', 'ReadVariableNames', false);
result = [double(strcmp(T.Var1{1}, 'Wang, San')), double(strcmp(T.Var1{2}, 'Li "Lei"')), double(strcmp(T.Var1{3}, '')), T.Var2(1), T.Var2(2), T.Var2(3)];
