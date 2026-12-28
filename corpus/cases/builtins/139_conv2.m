C = conv2(ones(2), ones(2));
D = conv2([1 2; 3 4], 2);
result = [C(:)', D(:)'];
