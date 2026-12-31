ok1 = strcmp(class(im2single([0 1])), 'single');
ok2 = strcmp(class(im2int16([1 2])), 'int16');
V = im2int16([1 -1]);
ok3 = V(1) == 1 && V(2) == -1;
result = double([ok1 ok2 ok3]);
