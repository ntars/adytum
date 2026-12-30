A = table([1;2;3], [10;20;30], 'VariableNames', {'K', 'VA'});
B = table([2;3;4], [200;300;400], 'VariableNames', {'K', 'VB'});
J = innerjoin(A, B);
result = [J.K', J.VA', J.VB'];
