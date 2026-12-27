A = table('K', [1;2;3], 'VA', [10;20;30]);
B = table('K', [2;3;4], 'VB', [200;300;400]);
J = innerjoin(A, B);
result = [J.K', J.VA', J.VB'];
