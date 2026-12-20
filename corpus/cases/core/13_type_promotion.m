a = int8(1) + 2;
b = single(1) + 2;
c = true + true;
d = int8(3) .* 2.6;
result = {class(a), class(b), class(c), double(a), double(b), double(c), double(d)};
