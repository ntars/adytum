L = bwlabel([1 1 0; 1 0 0; 0 0 1]);
r = regionprops(L);
k = knnsearch([1 2; 5 6], [4 5; 1 1]);
result = [L(1, 1), L(3, 3), r.Area(1), r.Area(2), k(1), k(2)];
