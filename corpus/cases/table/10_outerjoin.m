A = table('K', [1;2], 'VA', [10;20]);
B = table('K', [2;3], 'VB', [200;300]);
J = outerjoin(A, B);
result = [height(J), sum(double(~isnan(J.VA))), sum(double(~isnan(J.VB)))];
