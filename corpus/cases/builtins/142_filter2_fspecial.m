F = filter2(ones(3) / 9, ones(3));
H = fspecial('average', 2);
G = fspecial('gaussian', 3, 1);
result = [F(:)', H(:)', sum(G(:))];
