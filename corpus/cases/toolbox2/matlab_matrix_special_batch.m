H = invhilb(3);
ok1 = norm(hilb(3) * H - eye(3)) < 1e-12;
ok2 = H(1, 1) == 9 && H(2, 2) == 192;
W = wilkinson(5);
ok3 = max(abs(diag(W).' - [2 1 0 1 2])) < 1e-12;
ok4 = W(1, 2) == 1 && max(max(abs(W - W.'))) == 0;
result = double([ok1 ok2 ok3 ok4]);
