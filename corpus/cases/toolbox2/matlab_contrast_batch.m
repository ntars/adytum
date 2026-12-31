A = reshape(1:9, 3, 3) / 9;
B = adapthisteq(A);
ok1 = size(B, 1) == 3 && size(B, 2) == 3;
V = [zeros(1, 90), ones(1, 10)];
L = stretchlim(V, 0.05);
ok2 = L(1) == 0 && L(2) == 1 && L(1) <= L(2);
L2 = stretchlim([0 0.5 1], 0.01);
ok3 = L2(1) >= 0 && L2(2) <= 1 && L2(1) <= L2(2);
result = double([ok1 ok2 ok3]);
