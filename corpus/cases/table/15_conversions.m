S = struct2table(struct('age', {3;4}, 'name', {'a';'b'}));
A = array2table([1 2;3 4], 'VariableNames', {'a','b'});
C = cell2table({1,'x';2,'y'}, 'VariableNames', {'n','s'});
result = [double(strcmp(class(S.age), 'double')), S.age', A.a', C.n', double(isequal(table2array(A), [1 2; 3 4]))];
