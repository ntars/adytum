V = vander([1 2]);
H = hilb(2);
P = pascal(2);
K = hankel([1 2]);
C = compan([1 -3 2]);
d = detrend([1 2 4 4]);
result = [V(:)', H(:)', P(:)', K(:)', C(:)', d(:)'];
