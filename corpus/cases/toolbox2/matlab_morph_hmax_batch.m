% imhmax, imhmin, imextendedmax, imextendedmin (analytic).
I = zeros(4, 4);
I(1, 1) = 1;
I(1, 4) = 2;
E05 = zeros(4, 4);
E05(1, 1) = 0.5;
E05(1, 4) = 1.5;
ok1 = max(max(abs(imhmax(I, 0.5) - E05))) < 1e-12;
E15 = zeros(4, 4);
E15(1, 4) = 0.5;
ok2 = max(max(abs(imhmax(I, 1.5) - E15))) < 1e-12;
ok3 = isequal(imhmax(I, 0), I);
B15 = false(4, 4);
B15(1, 4) = true;
ok4 = isequal(imextendedmax(I, 1.5), B15);
B05 = false(4, 4);
B05(1, 1) = true;
B05(1, 4) = true;
ok5 = isequal(imextendedmax(I, 0.5), B05);

I2 = 2 * ones(4, 4);
I2(1, 1) = 1;
I2(1, 4) = 0.5;
Em = 2 * ones(4, 4);
Em(1, 4) = 1.7;
ok6 = max(max(abs(imhmin(I2, 1.2) - Em))) < 1e-12;
ok7 = max(max(abs(imhmin(I2, 0.5) - (-imhmax(-I2, 0.5))))) < 1e-12;
ok8 = isequal(imhmin(I2, 0), I2);
Bm = false(4, 4);
Bm(1, 4) = true;
ok9 = isequal(imextendedmin(I2, 1.2), Bm);
ok10 = max(max(abs(imhmin(I, 0.5) - (-imhmax(-I, 0.5))))) < 1e-12;

% Connectivity: diagonal contact with a higher pixel suppresses a maximum in 8-neighbourhood only
D = zeros(3, 3);
D(1, 1) = 1;
D(2, 2) = 2;
D(3, 3) = 1;
B8 = false(3, 3);
B8(2, 2) = true;
B4 = B8;
B4(1, 1) = true;
B4(3, 3) = true;
ok11 = isequal(imextendedmax(D, 0.5, 8), B8) && isequal(imextendedmax(D, 0.5, 4), B4);
% With the same value plateau, 4- and 8-connectivity both treat it as one plateau
P = zeros(3, 3);
P(1, 1) = 2; P(1, 2) = 2;
ok12 = isequal(imextendedmax(P, 0.5, 4), imextendedmax(P, 0.5, 8));
ok13 = isequal(imextendedmax(P, 0.5), logical(P == 2));
ok14 = false;
try
  imhmax(I, -1);
catch
  ok14 = true;
end
ok15 = false;
try
  imhmin(I, -1);
catch
  ok15 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15]);
