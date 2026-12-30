A = table([1;2], [10;20], 'VariableNames', {'K', 'VA'});
B = table([2;3], [200;300], 'VariableNames', {'K', 'VB'});
J = outerjoin(A, B);
result = [height(J), sum(double(~isnan(J.VA))), sum(double(~isnan(J.VB)))];
