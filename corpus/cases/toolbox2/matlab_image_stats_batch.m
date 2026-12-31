% decorrstretch/hough/bwskel/friedman (analytic).
A = zeros(2, 2, 2);
A(:,:,1) = [1 2; 3 4];
A(:,:,2) = [1 4; 2 3];
B = decorrstretch(A);
z1 = B(:,:,1);
z2 = B(:,:,2);
z1 = z1(:) - 2.5;
z2 = z2(:) - 2.5;
ok1 = abs(sum(z1 .* z2) / 4) < 1e-12 && abs(sum(z1 .^ 2) / 4 - 1.25) < 1e-12 && abs(sum(z2 .^ 2) / 4 - 1.25) < 1e-12;
m1 = B(:,:,1);
m2 = B(:,:,2);
ok2 = isequal(size(B), [2 2 2]) && strcmp(class(B), 'double') && abs(mean(m1(:)) - 2.5) < 1e-12 && abs(mean(m2(:)) - 2.5) < 1e-12;
ok3 = isequal(decorrstretch([1 2; 3 4]), [1 2; 3 4]);
C = ones(2, 2, 3) * 7;
Kc = decorrstretch(C);
ok4 = max(abs(Kc(:) - 7)) < 1e-12;
Au = uint8(A);
Bu = decorrstretch(Au);
ok5 = strcmp(class(Bu), 'uint8') && isequal(size(Bu), [2 2 2]);
ok6 = false;
try
  decorrstretch([1 NaN; 2 3]);
catch
  ok6 = true;
end
ok7 = false;
try
  decorrstretch(zeros(2, 2, 2, 2));
catch
  ok7 = true;
end
ok8 = false;
try
  decorrstretch(A, 1);
catch
  ok8 = true;
end

BW = false(7, 7);
BW(:, 1) = true;
[H, theta, rho] = hough(BW);
ok9 = isequal(size(H), [21 180]) && isequal(theta, -90:89) && isequal(rho, -10:10);
ok10 = max(H(:)) == 7 && sum(H(:)) == 7 * 180 && H(rho == 0, theta == 0) == 7;
BWx = false(7, 7);
BWx(2, :) = true;
[H2, theta2, rho2] = hough(BWx, 'Theta', [0 90]);
ok11 = max(H2(:, 1)) == 1 && H2(rho2 == 1, theta2 == 90) == 7;
[H3, theta3, rho3] = hough(BW, 'Theta', [0 90]);
ok12 = H3(rho3 == 0, theta3 == 0) == 7 && max(H3(:, 2)) == 1;
[H4, theta4, rho4] = hough(eye(5) > 0, 'Theta', [-45 45]);
ok13 = H4(rho4 == 0, theta4 == -45) == 5 && max(H4(:, 2)) == 1;
P1 = false(5, 5);
P1(1, 1) = true;
[Hp, tp, rp] = hough(P1);
ok14 = sum(Hp(:)) == 180 && max(Hp(:)) == 1 && all(all(Hp(rp == 0, :) == 1)) && sum(Hp(rp ~= 0, :)(:)) == 0;
[H5, theta5, rho5] = hough(BW, 'ThetaResolution', 45);
ok15 = isequal(theta5, [-90 -45 0 45]);
[H6, theta6, rho6] = hough(BW, 'RhoResolution', 2);
ok16 = numel(rho6) == 11 && rho6(1) == -10 && rho6(2) == -8;
ok17 = false;
try
  hough(zeros(2, 2, 2));
catch
  ok17 = true;
end
ok18 = false;
try
  hough([]);
catch
  ok18 = true;
end
ok19 = false;
try
  hough(BW, 'ThetaResolution', 0);
catch
  ok19 = true;
end
ok20 = false;
try
  hough(BW, 'Bogus', 1);
catch
  ok20 = true;
end

Z = zeros(4, 4);
Kz = bwskel(Z);
ok21 = ~any(Kz(:)) && islogical(Kz) && isequal(size(Kz), [4 4]);
Q = false(5, 5);
Q(2, 2) = true;
ok22 = isequal(bwskel(Q), Q);
L = false(5, 5);
L(2, 1:5) = true;
V = false(5, 5);
V(1:5, 2) = true;
ok23 = isequal(bwskel(L), L) && isequal(bwskel(V), V);
D = false(5, 5);
for k = 1:5
  D(k, k) = true;
end
ok24 = isequal(bwskel(D), D);
F = true(5, 5);
Kf = bwskel(F);
E = false(5, 5);
E(3, 3) = true;
ok25 = isequal(Kf, E);
R = false(5, 7);
R(2:4, 2:6) = true;
Kr = bwskel(R);
Er = false(5, 7);
Er(3, 3:4) = true;
ok26 = isequal(Kr, Er);
ok27 = isequal(bwskel(Kf), Kf) && isequal(bwskel(Kr), Kr);
ok28 = ~any(Kf(:) & ~F(:)) && ~any(Kr(:) & ~R(:));
ok29 = false;
try
  bwskel(false(2, 2, 2));
catch
  ok29 = true;
end
ok30 = false;
try
  bwskel([]);
catch
  ok30 = true;
end

X = [1 2 3; 1 3 2; 2 1 3];
p1 = friedman(X);
ok31 = abs(p1 - exp(-4 / 3)) < 1e-10;
p2 = friedman(X(:, [3 1 2]));
ok32 = abs(p2 - p1) < 1e-12;
p3 = friedman([1 2 3; 1 2 3; 1 2 3]);
ok33 = abs(p3 - exp(-3)) < 1e-10;
Xt = [1 1 2; 1 2 3; 2 3 1];
pt = friedman(Xt);
ok34 = abs(pt - exp(-7 / 11)) < 1e-10;
Xr = [1 2 3; 1 2 3; 1 2 3; 1 2 3; 1 2 3; 1 2 3];
pr = friedman(Xr, 2);
ok35 = abs(pr - exp(-3)) < 1e-10;
ok36 = false;
try
  friedman([1; 2; 3]);
catch
  ok36 = true;
end
ok37 = false;
try
  friedman(X, 0);
catch
  ok37 = true;
end
ok38 = false;
try
  friedman([1 2 3; 1 2 3; 1 2 3], 2);
catch
  ok38 = true;
end
ok39 = false;
try
  friedman([1 NaN 3; 1 2 3; 2 1 3]);
catch
  ok39 = true;
end
result = double([ok1 ok2 ok3 ok4 ok5 ok6 ok7 ok8 ok9 ok10 ok11 ok12 ok13 ok14 ok15 ok16 ok17 ok18 ok19 ok20 ok21 ok22 ok23 ok24 ok25 ok26 ok27 ok28 ok29 ok30 ok31 ok32 ok33 ok34 ok35 ok36 ok37 ok38 ok39]);
