h = histeq([0 0 1 1]);
t = graythresh([0 0 0 1 1 1]);
e = edge([0 0 0 0 0; 0 1 1 1 0; 0 1 1 1 0; 0 1 1 1 0; 0 0 0 0 0]);
result = [h(1), h(4), double(t > 0), sum(e(:))];
