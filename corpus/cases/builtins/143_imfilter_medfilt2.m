A = [1 2 3; 4 5 6; 7 8 9];
B = imfilter(A, [1]);
M = medfilt2([1 10 2; 3 4 5; 6 7 8], [3 3]);
result = [B(:)', M(:)'];
